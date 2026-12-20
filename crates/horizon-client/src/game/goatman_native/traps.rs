//! Sistema fisico de armadilhas do Goatman (laco de osso, fio de alarme e oferenda sangrenta).
//! Porte direto de `GoatmanTrapManager.java`.

pub const MAX_TRAPS_PER_DIMENSION: usize = 6;
pub const TRAP_LIFETIME_TICKS: u64 = 7200; // 6 minutos

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrapType {
    /// Laco oculto de fio/ossos no chao: prende, causa dano e alerta o Goatman.
    BoneSnare,
    /// Fio de alarme com sino/ossos: entrega a posicao exata ao Goatman.
    AlarmChime,
    /// Oferenda sangrenta (carne/tocha/ouro + poca de sangue): emboscada letal.
    BaitOffering,
}

impl TrapType {
    pub fn trigger_radius(self) -> f64 {
        match self {
            Self::BoneSnare => 1.35,
            Self::AlarmChime => 1.85,
            Self::BaitOffering => 2.1,
        }
    }

    pub fn alarm_noise_range(self) -> f64 {
        match self {
            Self::BoneSnare => 38.0,
            Self::AlarmChime => 54.0,
            Self::BaitOffering => 32.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActiveTrap {
    pub pos: (i32, i32, i32),
    pub kind: TrapType,
    pub placed_at_tick: u64,
}

#[derive(Default, Debug)]
pub struct TrapManager {
    traps: Vec<ActiveTrap>,
}

impl TrapManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn active_count(&self) -> usize {
        self.traps.len()
    }

    pub fn cleanup_expired(&mut self, now_tick: u64) {
        self.traps
            .retain(|t| now_tick.saturating_sub(t.placed_at_tick) <= TRAP_LIFETIME_TICKS);
    }

    pub fn count_near(&self, center: (i32, i32, i32), radius: f64) -> usize {
        let r2 = radius * radius;
        self.traps
            .iter()
            .filter(|t| {
                let dx = (t.pos.0 - center.0) as f64;
                let dy = (t.pos.1 - center.1) as f64;
                let dz = (t.pos.2 - center.2) as f64;
                dx * dx + dy * dy + dz * dz <= r2
            })
            .count()
    }

    pub fn try_place(
        &mut self,
        pos: (i32, i32, i32),
        kind: TrapType,
        now_tick: u64,
    ) -> bool {
        self.cleanup_expired(now_tick);
        if self.traps.len() >= MAX_TRAPS_PER_DIMENSION {
            return false;
        }
        if self.traps.iter().any(|t| t.pos == pos) {
            return false;
        }
        self.traps.push(ActiveTrap {
            pos,
            kind,
            placed_at_tick: now_tick,
        });
        true
    }

    /// Verifica se um jogador disparou alguma armadilha ativa e a remove ao acionar.
    pub fn check_trigger(
        &mut self,
        player_pos: (f64, f64, f64),
        now_tick: u64,
    ) -> Option<ActiveTrap> {
        self.cleanup_expired(now_tick);
        let idx = self.traps.iter().position(|t| {
            let cx = t.pos.0 as f64 + 0.5;
            let cy = t.pos.1 as f64 + 0.5;
            let cz = t.pos.2 as f64 + 0.5;
            let dx = player_pos.0 - cx;
            let dy = player_pos.1 - cy;
            let dz = player_pos.2 - cz;
            let r = t.kind.trigger_radius();
            dx * dx + dy * dy + dz * dz <= r * r
        })?;
        Some(self.traps.swap_remove(idx))
    }
}
