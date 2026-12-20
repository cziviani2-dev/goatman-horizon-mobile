//! Sistema de Covil Vivo em cavernas (evolucao Dia 1 -> Dia 3+, construcao gradual,
//! armadilhas na entrada e protecao rigorosa de blocos valiosos do jogador).
//! Porte direto de `GoatmanCaveLairManager.java`.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LairStage {
    /// Dia 0-1: Toca Inicial (fogueira apagada, ninho, ossos, teias e sangue).
    Stage1Initial = 1,
    /// Dia 2-3: Covil em Expansao (correntes no teto, soul_lantern, totens de aviso, 1-2 armadilhas).
    Stage2Expanding = 2,
    /// Dia 4+: Covil Fortificado (pilhas de ossos, barricadas parciais, gotejamento de sangue, ate 3 armadilhas).
    Stage3Fortified = 3,
}

impl LairStage {
    pub fn from_world_day(day: u64) -> Self {
        match day {
            0..=1 => Self::Stage1Initial,
            2..=3 => Self::Stage2Expanding,
            _ => Self::Stage3Fortified,
        }
    }

    pub fn max_props(self) -> usize {
        match self {
            Self::Stage1Initial => 8,
            Self::Stage2Expanding => 15,
            Self::Stage3Fortified => 24,
        }
    }

    pub fn max_entrance_traps(self) -> usize {
        match self {
            Self::Stage1Initial => 0,
            Self::Stage2Expanding => 2,
            Self::Stage3Fortified => 3,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LairPropKind {
    ExtinguishedCampfire,
    MossNest,
    BoneBlock,
    Cobweb,
    Bloodstain,
    HangingChain,
    SoulLantern,
    WarningTotem,
    BonePile,
    CorridorBarricade,
    EntranceBloodDrip,
}

#[derive(Clone, Debug)]
pub struct CaveLairState {
    pub center: (i32, i32, i32),
    pub props_placed: usize,
    pub traps_placed: usize,
    pub burst_remaining: u8,
    pub next_build_cooldown_ticks: u32,
}

impl CaveLairState {
    pub fn new(center: (i32, i32, i32)) -> Self {
        Self {
            center,
            props_placed: 0,
            traps_placed: 0,
            burst_remaining: 3,
            next_build_cooldown_ticks: 0,
        }
    }

    pub fn is_inside_radius(&self, pos: (i32, i32, i32)) -> bool {
        let dx = (pos.0 - self.center.0).abs();
        let dy = (pos.1 - self.center.1).abs();
        let dz = (pos.2 - self.center.2).abs();
        dx <= 16 && dz <= 16 && dy <= 8
    }

    pub fn is_fully_built_for(&self, stage: LairStage) -> bool {
        self.props_placed >= stage.max_props()
    }

    pub fn needs_entrance_trap(&self, stage: LairStage) -> bool {
        self.traps_placed < stage.max_entrance_traps()
    }

    pub fn record_prop_placed(&mut self, pseudo_rand: u32) {
        self.props_placed += 1;
        if self.burst_remaining > 1 {
            self.burst_remaining -= 1;
            self.next_build_cooldown_ticks = 140 + (pseudo_rand % 101); // 7s..12s
        } else {
            self.burst_remaining = 2 + ((pseudo_rand >> 4) % 3) as u8; // proxima rajada: 2..4 props
            self.next_build_cooldown_ticks = 200; // pausa pra dormitar no ninho
        }
    }

    /// Nunca sela um corredor estreito: exige largura >= 3 blocos para sobrar >= 2 livres.
    pub fn can_safely_narrow_corridor(corridor_open_width: u8) -> bool {
        corridor_open_width >= 3
    }
}

/// Protecao rigorosa de blocos (nunca substitui nem quebra blocos valiosos/indestrutiveis/minerios).
pub fn is_protected_block_id(block_id: &str) -> bool {
    let id = block_id.strip_prefix("minecraft:").unwrap_or(block_id);
    if id.contains("_ore")
        || id.ends_with("ore")
        || id.contains("ancient_debris")
        || id.contains("portal")
        || id.contains("command_block")
        || id.contains("spawner")
        || id.contains("_bed")
        || id.contains("_door")
        || id.contains("shulker_box")
    {
        return true;
    }
    matches!(
        id,
        "bedrock"
            | "barrier"
            | "light"
            | "structure_block"
            | "jigsaw"
            | "reinforced_deepslate"
            | "chest"
            | "trapped_chest"
            | "ender_chest"
            | "barrel"
            | "furnace"
            | "blast_furnace"
            | "smoker"
            | "crafting_table"
            | "enchanting_table"
            | "anvil"
            | "chipped_anvil"
            | "damaged_anvil"
            | "respawn_anchor"
            | "beacon"
            | "vault"
            | "water"
            | "lava"
            | "tnt"
    )
}
