//! Configuracao central do mod (espelha `goatman-common.toml` da versao NeoForge).

#[derive(Clone, Debug)]
pub struct GoatmanConfig {
    // [hearing]
    pub hearing_range_multiplier: f64,
    pub echo_enabled: bool,
    pub wool_soundproofing_strength: f64,
    pub blood_hour_hearing_boost: f64,
    pub bell_stun_enabled: bool,

    // [mimic]
    pub voice_mimic_enabled: bool,
    pub voice_mimic_cooldown_seconds: u32,

    // [ai_and_horror]
    pub underground_digging_enabled: bool,
    pub fire_repel_enabled: bool,
    pub block_break_time_multiplier: f64,
    pub cave_lair_building_enabled: bool,
}

impl Default for GoatmanConfig {
    fn default() -> Self {
        Self {
            hearing_range_multiplier: 1.0,
            echo_enabled: true,
            wool_soundproofing_strength: 1.0,
            blood_hour_hearing_boost: 1.75,
            bell_stun_enabled: true,
            voice_mimic_enabled: true,
            voice_mimic_cooldown_seconds: 38,
            underground_digging_enabled: true,
            fire_repel_enabled: true,
            block_break_time_multiplier: 1.0,
            cave_lair_building_enabled: true,
        }
    }
}

impl GoatmanConfig {
    pub fn clamped(mut self) -> Self {
        self.hearing_range_multiplier = self.hearing_range_multiplier.clamp(0.25, 2.5);
        self.wool_soundproofing_strength = self.wool_soundproofing_strength.clamp(0.0, 1.0);
        self.blood_hour_hearing_boost = self.blood_hour_hearing_boost.clamp(1.0, 2.5);
        self.voice_mimic_cooldown_seconds = self.voice_mimic_cooldown_seconds.clamp(10, 300);
        self.block_break_time_multiplier = self.block_break_time_multiplier.clamp(0.2, 3.0);
        self
    }

    pub fn voice_mimic_cooldown_ms(&self) -> u64 {
        (self.voice_mimic_cooldown_seconds as u64) * 1000
    }
}
