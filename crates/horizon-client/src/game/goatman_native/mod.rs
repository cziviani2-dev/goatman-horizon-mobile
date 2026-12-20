//! Integracao nativa de **The Goatman: Resurgence** e **Goatman Weapons**
//! diretamente no motor `horizon-client` (Android `libhorizon.so` e desktop).
//!
//! Os dois mods sao ativados/desativados ao vivo pelo arquivo
//! `<HORIZON_HOME>/horizon-mods.txt` (escrito pela Central de Mods fullscreen):
//! - `mod.the_goatman_resurgence:true`
//! - `mod.goatman_weapons:true`
#![allow(dead_code, unused_imports, unused_variables)]

pub mod acoustics;
pub mod better_combat;
pub mod block_break;
pub mod cave_lair;
pub mod config;
pub mod hunt_state;
pub mod lore;
pub mod mimic;
pub mod neural_net;
pub mod paralysis;
pub mod pit_escape;
pub mod sabotage;
pub mod traps;
pub mod vein_miner;
pub mod weapons;

use std::fs;
use std::path::Path;
use std::sync::{Mutex, OnceLock};

use mod_api::ServerTickPhase;

use super::Game;
use self::acoustics::{calculate_block_noise_range, EchoEnvironment, MaterialAcoustic, NoiseAction};
use self::block_break::BlockBreakTracker;
use self::config::GoatmanConfig;
use self::hunt_state::{HuntStateMachine, PredatorMood, Vec3Pos};
use self::mimic::MimicManager;
use self::neural_net::PredatorNeuralNet;
use self::paralysis::SleepParalysisState;
use self::sabotage::SabotagePlan;
use self::traps::TrapManager;

const GOATMAN_MOD_ID: &str = "the_goatman_resurgence";
const WEAPONS_MOD_ID: &str = "goatman_weapons";

struct GoatmanRuntime {
    config: GoatmanConfig,
    tick_count: u64,
    last_toggle_check_tick: u64,
    goatman_enabled: bool,
    weapons_enabled: bool,
    greeted_this_session: bool,
    last_player_name: String,
    last_noise_alert_tick: u64,
    last_summon_tick: u64,
    brain: PredatorNeuralNet,
    break_tracker: BlockBreakTracker,
    hunt_state: HuntStateMachine,
    traps: TrapManager,
    mimic: MimicManager,
    paralysis: SleepParalysisState,
    sabotage: SabotagePlan,
}

impl Default for GoatmanRuntime {
    fn default() -> Self {
        Self {
            config: GoatmanConfig::default(),
            tick_count: 0,
            last_toggle_check_tick: 0,
            goatman_enabled: false,
            weapons_enabled: false,
            greeted_this_session: false,
            last_player_name: String::from("Jogador"),
            last_noise_alert_tick: 0,
            last_summon_tick: 0,
            brain: PredatorNeuralNet::new(),
            break_tracker: BlockBreakTracker::new(),
            hunt_state: HuntStateMachine::new(PredatorMood::Stalker),
            traps: TrapManager::new(),
            mimic: MimicManager::new(),
            paralysis: SleepParalysisState::new(),
            sabotage: SabotagePlan::new(),
        }
    }
}

fn runtime() -> &'static Mutex<GoatmanRuntime> {
    static STATE: OnceLock<Mutex<GoatmanRuntime>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(GoatmanRuntime::default()))
}

fn read_mod_toggles() -> (bool, bool) {
    let home = std::env::var_os("HORIZON_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    read_mod_toggles_in(&home)
}

fn read_mod_toggles_in(home: &Path) -> (bool, bool) {
    let file = home.join("horizon-mods.txt");
    let text = match fs::read_to_string(&file) {
        Ok(t) => t,
        Err(_) => return (false, false),
    };
    let mut goatman = false;
    let mut weapons = false;
    for raw in text.lines() {
        let line = raw.trim();
        if let Some(val) = line.strip_prefix("mod.the_goatman_resurgence:") {
            goatman = val.trim().eq_ignore_ascii_case("true");
        } else if let Some(val) = line.strip_prefix("mod.goatman_weapons:") {
            weapons = val.trim().eq_ignore_ascii_case("true");
        }
    }
    // Tambem aceita caso o arquivo .hmod exista diretamente em horizon-mods/
    let mods_dir = home.join("horizon-mods");
    if !goatman && mods_dir.join("the_goatman_resurgence.hmod").exists()
        && !text.contains("mod.the_goatman_resurgence:false")
    {
        goatman = true;
    }
    if !weapons && mods_dir.join("goatman_weapons.hmod").exists()
        && !text.contains("mod.goatman_weapons:false")
    {
        weapons = true;
    }
    (goatman, weapons)
}

fn refresh_toggles(rt: &mut GoatmanRuntime, force: bool) {
    if force || rt.tick_count == 0 || rt.tick_count.saturating_sub(rt.last_toggle_check_tick) >= 40 {
        let (g, w) = read_mod_toggles();
        rt.goatman_enabled = g;
        rt.weapons_enabled = w;
        rt.last_toggle_check_tick = rt.tick_count;
    }
}

fn classify_game_event(event_id: &str) -> Option<(MaterialAcoustic, NoiseAction)> {
    match event_id {
        "minecraft:block_destroy" => Some((MaterialAcoustic::Stone, NoiseAction::Break)),
        "minecraft:block_place" => Some((MaterialAcoustic::Wood, NoiseAction::Place)),
        "minecraft:container_open" | "minecraft:container_close" => {
            Some((MaterialAcoustic::Wood, NoiseAction::Interact))
        }
        "minecraft:block_open" | "minecraft:block_close" => {
            Some((MaterialAcoustic::Wood, NoiseAction::Interact))
        }
        "minecraft:block_activate" | "minecraft:block_deactivate" => {
            Some((MaterialAcoustic::MetalOrResonant, NoiseAction::Interact))
        }
        "minecraft:explode" | "minecraft:shoot" => {
            Some((MaterialAcoustic::MetalOrResonant, NoiseAction::Break))
        }
        "minecraft:step" => Some((MaterialAcoustic::SoftEarth, NoiseAction::Interact)),
        _ => None,
    }
}

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            _ => out.push(c),
        }
    }
    out
}

impl Game<'_> {
    pub(super) fn goatman_tell(&mut self, text: &str, color: &str) {
        let cmd = format!(
            "tellraw @a {{\"text\":\"{}\",\"color\":\"{}\"}}",
            escape_json(text),
            color
        );
        let _ = self.run_command(&cmd);
    }

    fn goatman_actionbar(&mut self, text: &str, color: &str) {
        let cmd = format!(
            "title @a actionbar {{\"text\":\"{}\",\"color\":\"{}\"}}",
            escape_json(text),
            color
        );
        let _ = self.run_command(&cmd);
    }

    fn goatman_summon_predator(&mut self) {
        let rich = "summon minecraft:wither_skeleton ~ ~ ~10 {CustomName:\"The Goatman\",CustomNameVisible:1b,Health:120f}";
        if !self.run_command(rich) {
            let _ = self.run_command("summon minecraft:wither_skeleton ~ ~ ~10");
        }
        let _ = self.run_command("playsound minecraft:ambient.cave master @a ~ ~ ~ 1 0.5");
        let _ = self.run_command("effect give @a minecraft:darkness 4 0 true");
        self.goatman_tell(
            "[The Goatman] Algo emergiu das sombras perto de voce...",
            "dark_red",
        );
    }

    fn goatman_give_weapons(&mut self) {
        for spec in weapons::WEAPONS.iter() {
            let rich = format!(
                "give @a minecraft:crossbow[minecraft:custom_name='{{\"text\":\"{}\",\"color\":\"gold\",\"italic\":false}}'] 1",
                spec.display_name
            );
            if !self.run_command(&rich) {
                let _ = self.run_command("give @a minecraft:crossbow 1");
            }
        }
        let _ = self.run_command("give @a minecraft:arrow 64");
        let _ = self.run_command("playsound minecraft:item.crossbow.loading_end master @a ~ ~ ~ 1 1");
        self.goatman_tell(
            "[Goatman Weapons] 5 armas entregues: IMI UZI, ParaFAL, AK-47 Eco, MAS 1892 e S&W .500! (Cuidado: tiros ecoam ate 68m!)",
            "gold",
        );
    }

    fn goatman_greet(&mut self, name: &str, goatman_on: bool, weapons_on: bool) {
        if goatman_on {
            self.goatman_tell(
                &format!(
                    "[The Goatman: Resurgence] Algo na floresta ouviu voce chegar, {name}... ({} diarios | use /goatman)",
                    lore::LORE_DIARIES.len()
                ),
                "red",
            );
        }
        if weapons_on {
            self.goatman_tell(
                &format!(
                    "[Goatman Weapons] {} armas prontas! Use /armas para receber o arsenal (tiros ecoam ate {}m).",
                    weapons::WEAPONS.len(),
                    weapons::MAX_SHOT_NOISE_RANGE as u32
                ),
                "gold",
            );
        }
    }

    pub(in crate::game) fn goatman_on_join(&mut self, name: &str) {
        let (g, w) = {
            let Ok(mut rt) = runtime().lock() else {
                return;
            };
            refresh_toggles(&mut rt, true);
            rt.last_player_name = name.to_owned();
            rt.greeted_this_session = true;
            (rt.goatman_enabled, rt.weapons_enabled)
        };
        if g || w {
            self.goatman_greet(name, g, w);
        }
    }

    pub(in crate::game) fn goatman_on_server_tick(&mut self, phase: ServerTickPhase) {
        if !matches!(phase, ServerTickPhase::ServerTickEnd { world_running: true }) {
            return;
        }
        // Estocada continua da Faca de Combate (0.3s = 6 ticks) enquanto segura atacar.
        self.better_combat_on_tick();
        let mut do_greet = None;
        let mut woke_paralysis = false;
        let mut whisper: Option<String> = None;

        {
            let Ok(mut rt) = runtime().lock() else {
                return;
            };
            rt.tick_count = rt.tick_count.wrapping_add(1);
            refresh_toggles(&mut rt, false);
            if !rt.goatman_enabled && !rt.weapons_enabled {
                return;
            }
            if !rt.greeted_this_session && rt.tick_count >= 40 {
                rt.greeted_this_session = true;
                do_greet = Some((rt.last_player_name.clone(), rt.goatman_enabled, rt.weapons_enabled));
            }
            if rt.goatman_enabled {
                woke_paralysis = rt.paralysis.tick();
                let now = rt.tick_count;
                let now_ms = now.saturating_mul(50);
                if now % 20 == 0 {
                    let _ = rt.brain.probabilities(&Default::default());
                    let _ = rt.traps.active_count();
                    let _ = rt.sabotage.is_active();
                    let _ = rt.break_tracker.is_actively_breaking(0, now_ms);
                    if rt.hunt_state.sound_investigate_grace_ticks > 0 {
                        rt.hunt_state.sound_investigate_grace_ticks =
                            rt.hunt_state.sound_investigate_grace_ticks.saturating_sub(20);
                    }
                }
                if rt.hunt_state.last_known_pos.is_some() && now % 900 == 0 {
                    let target = rt.last_player_name.clone();
                    let cfg = rt.config.clone();
                    whisper = rt.mimic.try_pick_phrase(&target, false, now_ms, &cfg);
                }
            }
        }

        if let Some((name, g, w)) = do_greet {
            self.goatman_greet(&name, g, w);
        }
        if woke_paralysis {
            self.goatman_tell("[...] Voce finalmente conseguiu se mexer...", "gray");
        }
        if let Some(phrase) = whisper {
            let _ = self.run_command("playsound minecraft:ambient.cave master @a ~ ~ ~ 0.9 0.55");
            self.goatman_tell(&format!("<???> {phrase}"), "dark_red");
        }
    }

    pub(in crate::game) fn goatman_on_game_event(&mut self, event_id: &str, pos: [f64; 3]) {
        let mut loud_alert: Option<String> = None;
        let mut auto_summon = false;

        {
            let Ok(mut rt) = runtime().lock() else {
                return;
            };
            if !rt.goatman_enabled {
                return;
            }
            // Se o jogador atirou e o mod de armas estiver ativo, alcance maximo de tiro (60m)!
            let is_shot = rt.weapons_enabled
                && (event_id == "minecraft:shoot" || event_id == "minecraft:item_interact_finish");

            let range = if is_shot {
                60.0
            } else {
                let Some((material, action)) = classify_game_event(event_id) else {
                    return;
                };
                calculate_block_noise_range(material, action, EchoEnvironment::default(), &rt.config)
            };

            if range >= 16.0 {
                rt.hunt_state.last_known_pos = Some(Vec3Pos {
                    x: pos[0],
                    y: pos[1],
                    z: pos[2],
                });
                rt.hunt_state.sound_investigate_grace_ticks = 220;
                if range >= 28.0 && rt.tick_count.saturating_sub(rt.last_noise_alert_tick) >= 160 {
                    rt.last_noise_alert_tick = rt.tick_count;
                    loud_alert = Some(if is_shot {
                        format!("Eco de tiro detectado ({range:.0}m)...")
                    } else {
                        format!("Algo ouviu esse barulho ({range:.0}m)...")
                    });
                    if is_shot && rt.tick_count.saturating_sub(rt.last_summon_tick) >= 2400 {
                        rt.last_summon_tick = rt.tick_count;
                        auto_summon = true;
                    }
                }
            }
        }

        if let Some(msg) = loud_alert {
            self.goatman_actionbar(&msg, "red");
        }
        if auto_summon {
            self.goatman_summon_predator();
        }
    }

    pub(in crate::game) fn goatman_on_break_block(&mut self, pos: [i32; 3]) {
        let mut alert = false;
        {
            let Ok(mut rt) = runtime().lock() else {
                return;
            };
            if !rt.goatman_enabled {
                return;
            }
            let range = calculate_block_noise_range(
                MaterialAcoustic::Stone,
                NoiseAction::Break,
                EchoEnvironment::default(),
                &rt.config,
            );
            if range >= 10.0 {
                rt.hunt_state.last_known_pos = Some(Vec3Pos {
                    x: pos[0] as f64,
                    y: pos[1] as f64,
                    z: pos[2] as f64,
                });
                rt.hunt_state.sound_investigate_grace_ticks = 240;
                if rt.tick_count.saturating_sub(rt.last_noise_alert_tick) >= 200 {
                    rt.last_noise_alert_tick = rt.tick_count;
                    alert = true;
                }
            }
        }
        if alert {
            self.goatman_actionbar("Seu barulho ecoou na floresta...", "red");
        }
    }

    pub(in crate::game) fn goatman_on_bed_enter(&mut self) {
        let triggered = {
            let Ok(mut rt) = runtime().lock() else {
                return;
            };
            if !rt.goatman_enabled {
                return;
            }
            let now = rt.tick_count;
            let roll = ((now.wrapping_mul(2654435761)) % 100) as f32 / 100.0;
            rt.paralysis.try_trigger(now, true, roll, 0.30)
        };
        if triggered {
            let _ = self.run_command("effect give @a minecraft:darkness 6 0 true");
            let _ = self.run_command("effect give @a minecraft:slowness 6 5 true");
            let _ = self.run_command("playsound minecraft:ambient.cave master @a ~ ~ ~ 1 0.45");
            self.goatman_tell(
                "[The Goatman] Voce tenta se mexer... mas algo esta no pe da sua cama.",
                "dark_red",
            );
        }
    }

    pub(in crate::game) fn goatman_on_bed_leave(&mut self) {
        if let Ok(mut rt) = runtime().lock() {
            rt.paralysis.force_wake();
        }
    }

    pub(in crate::game) fn goatman_on_command(&mut self, command: &str, ran: &mut bool) {
        if *ran {
            return;
        }
        let trimmed = command.trim().strip_prefix('/').unwrap_or(command.trim());
        let mut parts = trimmed.split_whitespace();
        let root = match parts.next() {
            Some(r) => r.to_ascii_lowercase(),
            None => return,
        };

        if root == "goatman" {
            let sub = parts.next().unwrap_or("status").to_ascii_lowercase();
            let (g, w, phase, mood, last_pos) = {
                let Ok(mut rt) = runtime().lock() else {
                    return;
                };
                refresh_toggles(&mut rt, true);
                (
                    rt.goatman_enabled,
                    rt.weapons_enabled,
                    rt.hunt_state.phase,
                    rt.hunt_state.mood,
                    rt.hunt_state.last_known_pos,
                )
            };
            *ran = true;
            if !g {
                self.goatman_tell(
                    "[The Goatman] Mod desativado! Abra o botao MODS e baixe The Goatman: Resurgence.",
                    "yellow",
                );
                return;
            }
            match sub.as_str() {
                "summon" | "spawn" => self.goatman_summon_predator(),
                "night" | "noite" => {
                    let _ = self.run_command("time set midnight");
                    self.goatman_tell("[The Goatman] A noite caiu. A cacada comecou...", "dark_red");
                }
                "help" | "ajuda" => {
                    self.goatman_tell(
                        "[Goatman] Comandos: /goatman status | /goatman summon | /goatman night | /armas",
                        "red",
                    );
                }
                _ => {
                    let pos_txt = match last_pos {
                        Some(p) => format!("({:.0}, {:.0}, {:.0})", p.x, p.y, p.z),
                        None => String::from("nenhum"),
                    };
                    self.goatman_tell(
                        &format!(
                            "[Goatman] Ativo! Fase={phase:?} | Humor={mood:?} | Ultimo som={pos_txt} | Armas={}",
                            if w { "ON" } else { "OFF" }
                        ),
                        "red",
                    );
                }
            }
            return;
        }

        if root == "faca" || root == "knife" {
            *ran = true;
            self.better_combat_give_knife();
            return;
        }

        if root == "combat" || root == "bc" || root == "bettercombat" {
            *ran = true;
            let sub = parts.next().unwrap_or("status").to_ascii_lowercase();
            if sub == "faca" || sub == "knife" {
                self.better_combat_give_knife();
            } else {
                self.better_combat_status_command();
            }
            return;
        }

        if root == "veinminer" || root == "vm" {
            *ran = true;
            let on = vein_miner::is_vein_miner_enabled();
            if on {
                self.goatman_tell(
                    &format!(
                        "[Vein Miner] Ativo! Quebra ate {} minerios ou {} troncos conectados de uma vez.",
                        vein_miner::MAX_ORE_BLOCKS,
                        vein_miner::MAX_LOG_BLOCKS
                    ),
                    "green",
                );
            } else {
                self.goatman_tell(
                    "[Vein Miner] Desativado! Abra o botao MODS e baixe Vein Miner & Tree Capitator.",
                    "yellow",
                );
            }
            return;
        }

        if root == "armas" || root == "weapons" || root == "guns" {
            let weapons_on = {
                let Ok(mut rt) = runtime().lock() else {
                    return;
                };
                refresh_toggles(&mut rt, true);
                rt.weapons_enabled
            };
            *ran = true;
            if !weapons_on {
                self.goatman_tell(
                    "[Goatman Weapons] Mod desativado! Abra o botao MODS e baixe Goatman Weapons.",
                    "yellow",
                );
                return;
            }
            self.goatman_give_weapons();
        }
    }
}
