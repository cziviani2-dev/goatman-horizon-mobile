//! Sistema de paralisia do sono e pesadelos ao deitar na cama.
//! Porte de `SleepParalysisManager.java`.

pub const DEFAULT_PARALYSIS_DURATION_TICKS: u32 = 160; // 8 segundos
pub const DEFAULT_PARALYSIS_COOLDOWN_TICKS: u64 = 12_000; // 10 minutos

#[derive(Clone, Debug, Default)]
pub struct SleepParalysisState {
    pub active: bool,
    pub remaining_ticks: u32,
    pub last_triggered_tick: u64,
    pub has_triggered_once: bool,
}

impl SleepParalysisState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn try_trigger(
        &mut self,
        now_tick: u64,
        is_night: bool,
        roll_0_to_1: f32,
        chance: f32,
    ) -> bool {
        if self.active || !is_night {
            return false;
        }
        if self.has_triggered_once
            && now_tick.saturating_sub(self.last_triggered_tick) < DEFAULT_PARALYSIS_COOLDOWN_TICKS
        {
            return false;
        }
        if roll_0_to_1 >= chance.clamp(0.0, 1.0) {
            return false;
        }
        self.active = true;
        self.remaining_ticks = DEFAULT_PARALYSIS_DURATION_TICKS;
        self.last_triggered_tick = now_tick;
        self.has_triggered_once = true;
        true
    }

    /// Avanca 1 tick. Retorna `true` no exato tick em que o jogador acorda.
    pub fn tick(&mut self) -> bool {
        if !self.active {
            return false;
        }
        if self.remaining_ticks > 1 {
            self.remaining_ticks -= 1;
            return false;
        }
        self.remaining_ticks = 0;
        self.active = false;
        true
    }

    pub fn force_wake(&mut self) {
        self.active = false;
        self.remaining_ticks = 0;
    }
}
