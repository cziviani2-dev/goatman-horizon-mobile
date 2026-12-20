//! Vein Miner & Tree Capitator nativo no `horizon-client`.
//! Controlado ao vivo por `mod.vein_miner:true/false` em `<HORIZON_HOME>/horizon-mods.txt`.
use std::collections::{HashSet, VecDeque};
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use horizon_world::registry::BlockStateId;

use super::Game;

pub const MAX_ORE_BLOCKS: usize = 32;
pub const MAX_LOG_BLOCKS: usize = 48;

static IN_VEIN_MINE: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VeinKind {
    Ore,
    Log,
}

pub fn classify_block(block_id: &str) -> Option<(&str, VeinKind)> {
    let bare = block_id.strip_prefix("minecraft:").unwrap_or(block_id);
    if bare.ends_with("_log")
        || bare.ends_with("_wood")
        || bare.ends_with("_stem")
        || bare.ends_with("_hyphae")
    {
        return Some((bare, VeinKind::Log));
    }
    if bare.ends_with("_ore") {
        let family = bare.strip_prefix("deepslate_").unwrap_or(bare);
        return Some((family, VeinKind::Ore));
    }
    if bare == "ancient_debris" {
        return Some((bare, VeinKind::Ore));
    }
    None
}

fn is_vein_miner_enabled_in(home: &Path) -> bool {
    let file = home.join("horizon-mods.txt");
    let text = match fs::read_to_string(&file) {
        Ok(t) => t,
        Err(_) => {
            return home.join("horizon-mods").join("vein_miner.hmod").exists();
        }
    };
    let mut enabled = false;
    let mut explicit_false = false;
    for raw in text.lines() {
        let line = raw.trim();
        if let Some(val) = line.strip_prefix("mod.vein_miner:") {
            if val.trim().eq_ignore_ascii_case("true") {
                enabled = true;
            } else if val.trim().eq_ignore_ascii_case("false") {
                explicit_false = true;
            }
        }
    }
    if !enabled && !explicit_false && home.join("horizon-mods").join("vein_miner.hmod").exists() {
        enabled = true;
    }
    enabled
}

pub fn is_vein_miner_enabled() -> bool {
    let home = std::env::var_os("HORIZON_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    is_vein_miner_enabled_in(&home)
}

impl Game<'_> {
    pub(in crate::game) fn vein_miner_on_destroy(&mut self, origin: [i32; 3], state: BlockStateId) {
        if IN_VEIN_MINE.swap(true, Ordering::SeqCst) {
            return;
        }
        struct ResetGuard;
        impl Drop for ResetGuard {
            fn drop(&mut self) {
                IN_VEIN_MINE.store(false, Ordering::SeqCst);
            }
        }
        let _guard = ResetGuard;

        if !is_vein_miner_enabled() {
            return;
        }

        let origin_name = self.res.facts().get(state).name.to_string();
        let Some((family, kind)) = classify_block(&origin_name) else {
            return;
        };
        let family = family.to_owned();
        let max_blocks = match kind {
            VeinKind::Ore => MAX_ORE_BLOCKS,
            VeinKind::Log => MAX_LOG_BLOCKS,
        };

        // BFS 26-vizinhos a partir do bloco que acabou de ser quebrado.
        let mut queue: VecDeque<[i32; 3]> = VecDeque::new();
        let mut visited: HashSet<[i32; 3]> = HashSet::new();
        let mut to_break: Vec<[i32; 3]> = Vec::new();
        visited.insert(origin);
        queue.push_back(origin);

        while let Some(cur) = queue.pop_front() {
            if to_break.len() >= max_blocks {
                break;
            }
            for dx in -1..=1 {
                for dy in -1..=1 {
                    for dz in -1..=1 {
                        if dx == 0 && dy == 0 && dz == 0 {
                            continue;
                        }
                        let next = [cur[0] + dx, cur[1] + dy, cur[2] + dz];
                        if !visited.insert(next) {
                            continue;
                        }
                        // Para arvores, nao desce abaixo de 2 blocos da base do corte.
                        if kind == VeinKind::Log && next[1] < origin[1] - 2 {
                            continue;
                        }
                        let bstate = self.world.block(next[0], next[1], next[2]);
                        let bname = self.res.facts().get(bstate).name.as_ref();
                        if let Some((n_family, n_kind)) = classify_block(bname) {
                            if n_kind == kind && n_family == family {
                                to_break.push(next);
                                queue.push_back(next);
                                if to_break.len() >= max_blocks {
                                    break;
                                }
                            }
                        }
                    }
                    if to_break.len() >= max_blocks {
                        break;
                    }
                }
                if to_break.len() >= max_blocks {
                    break;
                }
            }
        }

        if to_break.is_empty() {
            return;
        }

        let mut broken = 0usize;
        for pos in to_break {
            let cmd = format!("setblock {} {} {} minecraft:air destroy", pos[0], pos[1], pos[2]);
            if self.run_command(&cmd) {
                broken += 1;
            }
        }

        if broken > 0 {
            let label = match kind {
                VeinKind::Ore => format!("Vein Miner: +{broken} minerios quebrados!"),
                VeinKind::Log => format!("Tree Capitator: +{broken} troncos derrubados!"),
            };
            self.run_command(&format!(
                "title @a actionbar {{\"text\":\"{label}\",\"color\":\"green\"}}"
            ));
            // Barulho grande alerta o Goatman (se estiver ativo)!
            if broken >= 3 {
                self.goatman_on_game_event(
                    "minecraft:explode",
                    [origin[0] as f64, origin[1] as f64, origin[2] as f64],
                );
            }
        }
    }
}
