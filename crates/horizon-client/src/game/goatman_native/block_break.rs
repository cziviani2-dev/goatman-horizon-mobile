//! Sistema unificado de quebra progressiva de blocos por durabilidade real.
//! Porte direto de `GoatmanBlockBreakManager.java`.

use super::config::GoatmanConfig;
use std::collections::HashMap;

pub const NORMAL_HIT_INTERVAL_TICKS: u64 = 10; // 0.50s
pub const PHASE2_HIT_INTERVAL_TICKS: u64 = 7; // 0.35s
pub const STALE_RESET_TICKS: u64 = 140; // 7.0s sem golpe -> limpa rachadura

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockDurabilityCategory {
    /// Vidro, painel, gelo, folhas, teia, glowstone.
    Fragile,
    /// Terra, grama, areia, cascalho, la, neve, musgo, feno.
    Soft,
    /// Portas, alcapoes, portoes, baus, barris e camas de madeira.
    WoodOpening,
    /// Tabuas, troncos, cercas e madeira pesada.
    WoodHeavy,
    /// Pedra comum, pedregulho, tijolos, concreto, terracota.
    Stone,
    /// Ardosia profunda (deepslate), basalto, blackstone, minerios duros.
    Deepslate,
    /// Metal, ferro, cobre, grades, porta de ferro.
    Metal,
    /// Bigorna.
    Anvil,
    /// Obsidiana / ancient debris.
    Obsidian,
    /// Blocos de outros mods com dureza arbitraria.
    Custom(i32),
}

pub fn hits_required(
    category: BlockDurabilityCategory,
    phase2: bool,
    cfg: &GoatmanConfig,
) -> u32 {
    let base: u32 = match category {
        BlockDurabilityCategory::Fragile => 1,
        BlockDurabilityCategory::Soft => {
            if phase2 { 1 } else { 2 }
        }
        BlockDurabilityCategory::WoodOpening => {
            if phase2 { 2 } else { 3 }
        }
        BlockDurabilityCategory::WoodHeavy => {
            if phase2 { 2 } else { 4 }
        }
        BlockDurabilityCategory::Stone => {
            if phase2 { 3 } else { 6 }
        }
        BlockDurabilityCategory::Deepslate => {
            if phase2 { 4 } else { 9 }
        }
        BlockDurabilityCategory::Metal => {
            if phase2 { 6 } else { 14 }
        }
        BlockDurabilityCategory::Anvil => {
            if phase2 { 8 } else { 18 }
        }
        BlockDurabilityCategory::Obsidian => {
            if phase2 { 18 } else { 36 }
        }
        BlockDurabilityCategory::Custom(hardness_tenths) => {
            let h = (hardness_tenths as f32) / 10.0;
            let raw = (2.0 + h * 2.1).round().clamp(1.0, 40.0) as u32;
            if phase2 {
                ((raw as f64) * 0.48).ceil().max(1.0) as u32
            } else {
                raw
            }
        }
    };

    if base <= 1 && cfg.block_break_time_multiplier <= 1.5 {
        return 1;
    }
    ((base as f64) * cfg.block_break_time_multiplier)
        .round()
        .max(1.0) as u32
}

pub fn hit_interval_ticks(phase2: bool) -> u64 {
    if phase2 {
        PHASE2_HIT_INTERVAL_TICKS
    } else {
        NORMAL_HIT_INTERVAL_TICKS
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HitOutcome {
    /// Em cooldown de golpe.
    Cooldown,
    /// Golpe aplicado; bloco ainda intacto com estagio de rachadura 1..=9.
    Cracked { stage: u8, hits_done: u32, hits_needed: u32 },
    /// Golpe final; bloco deve quebrar agora.
    Broken,
}

#[derive(Clone, Copy, Debug)]
struct Progress {
    hits_done: u32,
    hits_needed: u32,
    last_hit_tick: u64,
}

#[derive(Default, Debug)]
pub struct BlockBreakTracker {
    progress: HashMap<(i32, i32, i32), Progress>,
    last_entity_hit: HashMap<u64, u64>,
}

impl BlockBreakTracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_actively_breaking(&self, entity_id: u64, now_tick: u64) -> bool {
        self.last_entity_hit
            .get(&entity_id)
            .is_some_and(|&t| now_tick.saturating_sub(t) <= 35)
    }

    pub fn hit(
        &mut self,
        entity_id: u64,
        pos: (i32, i32, i32),
        category: BlockDurabilityCategory,
        phase2: bool,
        now_tick: u64,
        cfg: &GoatmanConfig,
    ) -> HitOutcome {
        let interval = hit_interval_ticks(phase2);
        if let Some(&prev) = self.last_entity_hit.get(&entity_id) {
            if now_tick.saturating_sub(prev) < interval {
                return HitOutcome::Cooldown;
            }
        }

        let needed = hits_required(category, phase2, cfg);
        let entry = self.progress.entry(pos).or_insert(Progress {
            hits_done: 0,
            hits_needed: needed,
            last_hit_tick: now_tick,
        });
        if now_tick.saturating_sub(entry.last_hit_tick) > STALE_RESET_TICKS {
            entry.hits_done = 0;
        }
        entry.hits_needed = needed;
        entry.last_hit_tick = now_tick;
        entry.hits_done += 1;
        self.last_entity_hit.insert(entity_id, now_tick);

        if entry.hits_done >= entry.hits_needed {
            self.progress.remove(&pos);
            return HitOutcome::Broken;
        }
        let stage = (((entry.hits_done as f64) / (entry.hits_needed as f64)) * 9.0)
            .floor()
            .clamp(1.0, 9.0) as u8;
        HitOutcome::Cracked {
            stage,
            hits_done: entry.hits_done,
            hits_needed: entry.hits_needed,
        }
    }

    pub fn cleanup_stale(&mut self, now_tick: u64) -> Vec<(i32, i32, i32)> {
        let stale: Vec<_> = self
            .progress
            .iter()
            .filter(|(_, p)| now_tick.saturating_sub(p.last_hit_tick) > STALE_RESET_TICKS)
            .map(|(&pos, _)| pos)
            .collect();
        for pos in &stale {
            self.progress.remove(pos);
        }
        stale
    }
}
