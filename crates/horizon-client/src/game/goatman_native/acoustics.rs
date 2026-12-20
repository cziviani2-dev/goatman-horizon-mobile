//! Sistema de audicao por material + eco acustico 6-direcoes + despertar de covil.
//! Porte direto de `GoatmanHearingEvents.java`.

use super::config::GoatmanConfig;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoiseAction {
    Break,
    Place,
    Interact,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaterialAcoustic {
    /// La, carpete, musgo, neve, cama, esponja, teia.
    SoundDampening,
    /// Folhas, flores, feno, plantas.
    LeavesOrPlants,
    /// Terra, grama, areia, cascalho, argila, lama.
    SoftEarth,
    /// Tabuas, troncos, portas/baus de madeira.
    Wood,
    /// Pedra, ardosia, tijolo, concreto, osso, espeleotema, obsidiana.
    Stone,
    /// Metal, ferro, cobre, ametista, correntes, bigorna.
    MetalOrResonant,
    /// Vidro, painel de vidro, gelo, glowstone, lanterna do mar.
    GlassOrIce,
}

impl MaterialAcoustic {
    pub fn base_range(self, action: NoiseAction) -> f64 {
        match (self, action) {
            (Self::SoundDampening, NoiseAction::Break) => 4.5,
            (Self::SoundDampening, NoiseAction::Place) => 2.5,
            (Self::SoundDampening, NoiseAction::Interact) => 3.0,

            (Self::LeavesOrPlants, NoiseAction::Break) => 6.5,
            (Self::LeavesOrPlants, NoiseAction::Place) => 3.8,
            (Self::LeavesOrPlants, NoiseAction::Interact) => 4.5,

            (Self::SoftEarth, NoiseAction::Break) => 10.5,
            (Self::SoftEarth, NoiseAction::Place) => 6.5,
            (Self::SoftEarth, NoiseAction::Interact) => 6.0,

            (Self::Wood, NoiseAction::Break) => 18.0,
            (Self::Wood, NoiseAction::Place) => 11.0,
            (Self::Wood, NoiseAction::Interact) => 13.0,

            (Self::Stone, NoiseAction::Break) => 28.0,
            (Self::Stone, NoiseAction::Place) => 16.0,
            (Self::Stone, NoiseAction::Interact) => 10.0,

            (Self::MetalOrResonant, NoiseAction::Break) => 40.0,
            (Self::MetalOrResonant, NoiseAction::Place) => 24.0,
            (Self::MetalOrResonant, NoiseAction::Interact) => 24.0,

            (Self::GlassOrIce, NoiseAction::Break) => 48.0,
            (Self::GlassOrIce, NoiseAction::Place) => 14.0,
            (Self::GlassOrIce, NoiseAction::Interact) => 12.0,
        }
    }

    pub fn step_multiplier(self) -> f64 {
        match self {
            Self::SoundDampening => 0.22,
            Self::LeavesOrPlants => 0.42,
            Self::SoftEarth => 0.58,
            Self::Wood => 0.90,
            Self::Stone => 1.12,
            Self::MetalOrResonant => 1.32,
            Self::GlassOrIce => 1.15,
        }
    }
}

/// Resumo geometrico de uma amostra nas 6 direcoes (ate 8 blocos).
#[derive(Clone, Copy, Debug, Default)]
pub struct EchoEnvironment {
    pub open_sky: bool,
    pub enclosed_sides: u8,
    pub hard_walls: u8,
    pub damp_walls: u8,
}

pub fn compute_echo_multiplier(
    env: EchoEnvironment,
    source: MaterialAcoustic,
    cfg: &GoatmanConfig,
) -> f64 {
    if !cfg.echo_enabled {
        return 1.0;
    }

    let mut mult = if env.open_sky { 0.88 } else { 1.06 };
    let wool_strength = cfg.wool_soundproofing_strength.clamp(0.0, 1.0);

    if !env.open_sky {
        if env.enclosed_sides >= 5 {
            mult += 0.14;
        } else if env.enclosed_sides >= 3 {
            mult += 0.06;
        }
    }

    mult += (env.hard_walls as f64 * 0.04).min(0.20);
    mult -= (env.damp_walls as f64 * 0.09).min(0.42) * wool_strength;

    match source {
        MaterialAcoustic::SoundDampening => mult *= 1.0 - 0.35 * wool_strength,
        MaterialAcoustic::GlassOrIce | MaterialAcoustic::MetalOrResonant => mult *= 1.15,
        _ => {}
    }

    mult.clamp(0.48, 1.38)
}

pub fn calculate_block_noise_range(
    source: MaterialAcoustic,
    action: NoiseAction,
    env: EchoEnvironment,
    cfg: &GoatmanConfig,
) -> f64 {
    let base = source.base_range(action);
    let echo = compute_echo_multiplier(env, source, cfg);
    (base * echo * cfg.hearing_range_multiplier).clamp(2.0, 68.0)
}

pub fn get_step_noise_multiplier(
    ground: MaterialAcoustic,
    env: EchoEnvironment,
    leather_boots: bool,
    cfg: &GoatmanConfig,
) -> f64 {
    let echo = compute_echo_multiplier(env, ground, cfg);
    let step_echo = 1.0 + (echo - 1.0) * 0.65;
    let boot_mult = if leather_boots { 0.45 } else { 1.0 };
    (ground.step_multiplier() * step_echo * boot_mult * cfg.hearing_range_multiplier)
        .clamp(0.08, 3.0)
}

/// Regra realista de sono leve no covil diurno:
/// - Sons baixos (< 13m efetivos) NAO acordam o Goatman, exceto se forem a <= 4.0m dele.
/// - Sons altos/ecoantes (>= 13m efetivos dentro do alcance) acordam ele em modo territorial!
pub fn should_wake_sleeping_lair(effective_range: f64, distance: f64) -> bool {
    if distance > effective_range {
        return false;
    }
    effective_range >= 13.0 || distance <= 4.0
}
