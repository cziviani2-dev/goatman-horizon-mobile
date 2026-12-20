//! Better Combat nativo no `horizon-client`.
//! Controlado ao vivo por `mod.better_combat:true/false` em `<HORIZON_HOME>/horizon-mods.txt`.
use std::fs;
use std::path::Path;
use std::sync::{Mutex, OnceLock};

use super::Game;

pub const COMBO_RESET_TICKS: u64 = 35; // ~1.75s

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeaponClass {
    Sword,
    Axe,
    Hoe,
    Pickaxe,
    Shovel,
    Trident,
    Mace,
    Unarmed,
}

#[derive(Clone, Copy, Debug)]
pub struct ComboMove {
    pub label: &'static str,
    pub damage_mult: f32,
    pub force_sweep: bool,
    pub pitch: f32,
    pub finisher: bool,
}

impl WeaponClass {
    pub fn from_item_id(item_id: &str) -> Self {
        let bare = item_id.strip_prefix("minecraft:").unwrap_or(item_id);
        if bare.is_empty() || bare == "air" {
            Self::Unarmed
        } else if bare.ends_with("_sword") {
            Self::Sword
        } else if bare.ends_with("_axe") {
            Self::Axe
        } else if bare.ends_with("_hoe") {
            Self::Hoe
        } else if bare.ends_with("_pickaxe") {
            Self::Pickaxe
        } else if bare.ends_with("_shovel") {
            Self::Shovel
        } else if bare == "trident" {
            Self::Trident
        } else if bare == "mace" {
            Self::Mace
        } else {
            Self::Unarmed
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Sword => "Espada",
            Self::Axe => "Machado",
            Self::Hoe => "Foice",
            Self::Pickaxe => "Picareta",
            Self::Shovel => "Pa",
            Self::Trident => "Tridente",
            Self::Mace => "Maca",
            Self::Unarmed => "Punho",
        }
    }

    pub fn moves(self) -> &'static [ComboMove] {
        match self {
            Self::Sword => &[
                ComboMove { label: "Corte Direito", damage_mult: 1.00, force_sweep: true, pitch: 0.92, finisher: false },
                ComboMove { label: "Corte Esquerdo", damage_mult: 1.05, force_sweep: true, pitch: 1.05, finisher: false },
                ComboMove { label: "ESTOCADA FINAL!", damage_mult: 1.35, force_sweep: true, pitch: 1.28, finisher: true },
            ],
            Self::Axe => &[
                ComboMove { label: "Corte Vertical", damage_mult: 1.15, force_sweep: true, pitch: 0.78, finisher: false },
                ComboMove { label: "GOLPE BRUTAL!", damage_mult: 1.40, force_sweep: true, pitch: 0.62, finisher: true },
            ],
            Self::Hoe => &[
                ComboMove { label: "Ceifa Direita", damage_mult: 1.00, force_sweep: true, pitch: 1.10, finisher: false },
                ComboMove { label: "Ceifa Esquerda", damage_mult: 1.05, force_sweep: true, pitch: 1.22, finisher: false },
                ComboMove { label: "GIRO CEIFADOR!", damage_mult: 1.30, force_sweep: true, pitch: 1.40, finisher: true },
            ],
            Self::Pickaxe => &[
                ComboMove { label: "Golpe Lateral", damage_mult: 1.00, force_sweep: false, pitch: 0.90, finisher: false },
                ComboMove { label: "ESMAGAR!", damage_mult: 1.22, force_sweep: true, pitch: 0.72, finisher: true },
            ],
            Self::Shovel => &[
                ComboMove { label: "Varredura", damage_mult: 1.00, force_sweep: true, pitch: 0.95, finisher: false },
                ComboMove { label: "IMPACTO!", damage_mult: 1.18, force_sweep: true, pitch: 0.80, finisher: true },
            ],
            Self::Trident => &[
                ComboMove { label: "Estocada Longa", damage_mult: 1.10, force_sweep: false, pitch: 1.08, finisher: false },
                ComboMove { label: "PERFURACAO!", damage_mult: 1.35, force_sweep: true, pitch: 1.32, finisher: true },
            ],
            Self::Mace => &[
                ComboMove { label: "Impacto Pesado", damage_mult: 1.20, force_sweep: true, pitch: 0.68, finisher: false },
                ComboMove { label: "SISMICO!", damage_mult: 1.50, force_sweep: true, pitch: 0.50, finisher: true },
            ],
            Self::Unarmed => &[
                ComboMove { label: "Jab", damage_mult: 1.00, force_sweep: false, pitch: 1.00, finisher: false },
                ComboMove { label: "Direto", damage_mult: 1.05, force_sweep: false, pitch: 1.12, finisher: false },
                ComboMove { label: "GANCHO!", damage_mult: 1.25, force_sweep: false, pitch: 1.30, finisher: true },
            ],
        }
    }
}

#[derive(Default, Debug)]
struct ComboState {
    last_weapon: Option<WeaponClass>,
    step: usize,
    last_hit_tick: u64,
    total_hits: u64,
    total_finishers: u64,
}

fn state() -> &'static Mutex<ComboState> {
    static STATE: OnceLock<Mutex<ComboState>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(ComboState::default()))
}

fn is_better_combat_enabled_in(home: &Path) -> bool {
    let file = home.join("horizon-mods.txt");
    let text = match fs::read_to_string(&file) {
        Ok(t) => t,
        Err(_) => return home.join("horizon-mods").join("better_combat.hmod").exists(),
    };
    let mut enabled = false;
    let mut explicit_false = false;
    for raw in text.lines() {
        let line = raw.trim();
        if let Some(val) = line.strip_prefix("mod.better_combat:") {
            if val.trim().eq_ignore_ascii_case("true") {
                enabled = true;
            } else if val.trim().eq_ignore_ascii_case("false") {
                explicit_false = true;
            }
        }
    }
    if !enabled && !explicit_false && home.join("horizon-mods").join("better_combat.hmod").exists() {
        enabled = true;
    }
    enabled
}

pub fn is_better_combat_enabled() -> bool {
    let home = std::env::var_os("HORIZON_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    is_better_combat_enabled_in(&home)
}

impl Game<'_> {
    pub(in crate::game) fn better_combat_on_sweep(
        &mut self,
        _target: &str,
        sweeping: &mut bool,
    ) {
        if !is_better_combat_enabled() {
            return;
        }
        let item_id = self
            .held()
            .map(|s| s.item.to_string())
            .unwrap_or_else(|| String::from("minecraft:air"));
        let weapon = WeaponClass::from_item_id(&item_id);
        let now = self.world.game_time.max(0) as u64;

        let (step_num, total_steps, mv) = {
            let Ok(mut st) = state().lock() else {
                return;
            };
            let moves = weapon.moves();
            let expired = st.last_hit_tick == 0
                || now.saturating_sub(st.last_hit_tick) > COMBO_RESET_TICKS
                || st.last_weapon != Some(weapon);
            let idx = if expired { 0 } else { (st.step + 1) % moves.len() };
            st.last_weapon = Some(weapon);
            st.step = idx;
            st.last_hit_tick = now;
            st.total_hits = st.total_hits.wrapping_add(1);
            let mv = moves[idx];
            if mv.finisher {
                st.total_finishers = st.total_finishers.wrapping_add(1);
            }
            (idx + 1, moves.len(), mv)
        };

        if mv.force_sweep {
            *sweeping = true;
        }

        // Feedback visual + sonoro do combo
        let sound_cmd = format!(
            "playsound minecraft:entity.player.attack.sweep master @a ~ ~ ~ 0.9 {:.2}",
            mv.pitch
        );
        let _ = self.run_command(&sound_cmd);

        let color = if mv.finisher { "gold" } else { "white" };
        let bar = format!(
            "title @a actionbar {{\"text\":\"Combo {step_num}/{total_steps} — {} ({:.2}x)\",\"color\":\"{color}\"}}",
            mv.label, mv.damage_mult
        );
        let _ = self.run_command(&bar);

        // Finalizador: dano em area extra + particulas + alerta acustico para o Goatman!
        if mv.finisher {
            let _ = self.run_command(
                "particle minecraft:sweep_attack ~ ~1.1 ~1 0.8 0.2 0.8 0 4"
            );
            let _ = self.run_command(
                "execute at @p run damage @e[type=!player,distance=..3.6,limit=4,sort=nearest] 3 minecraft:player_attack by @p"
            );
            let _ = self.run_command(
                "playsound minecraft:entity.player.attack.crit master @a ~ ~ ~ 0.9 1.0"
            );
            if let Some(p) = self.player.as_ref() {
                let pos = [p.position.x, p.position.y, p.position.z];
                self.goatman_on_game_event("minecraft:block_activate", pos);
            }
        }
    }

    pub(in crate::game) fn better_combat_status_command(&mut self) {
        if !is_better_combat_enabled() {
            self.goatman_tell(
                "[Better Combat] Desativado! Abra o botao MODS e baixe Better Combat (Horizon).",
                "yellow",
            );
            return;
        }
        let item_id = self
            .held()
            .map(|s| s.item.to_string())
            .unwrap_or_else(|| String::from("minecraft:air"));
        let weapon = WeaponClass::from_item_id(&item_id);
        let (hits, finishers) = state()
            .lock()
            .ok()
            .map(|st| (st.total_hits, st.total_finishers))
            .unwrap_or((0, 0));
        self.goatman_tell(
            &format!(
                "[Better Combat] Ativo! Arma={} ({} golpes) | Acertos={} | Finalizadores={}",
                weapon.display_name(),
                weapon.moves().len(),
                hits,
                finishers
            ),
            "gold",
        );
    }
}
