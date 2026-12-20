//! Maquina de estados de caca do Goatman + travas anti-conflito auditadas.
//! Porte direto das regras consolidadas de `GoatmanHuntGoal.java`, `GoatmanPitEscapeGoal.java`,
//! `GoatmanDarkLairGoal.java` e `GoatmanEntity.java`.

use super::acoustics::should_wake_sleeping_lair;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HuntPhase {
    Idle,
    Creep,
    Stare,
    Investigate,
    Chase,
    WallBreach,
    HouseRansack,
    HouseSabotage,
    HorrorEvent,
    PitEscape,
    DarkLair,
    Flee,
    Depart,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PredatorMood {
    /// Espreitador paciente (mais fake-out + armadilhas).
    Stalker,
    /// Selvagem furioso (arromba mais rapido + busca agressiva).
    Feral,
    /// Psicologico (sons fantasmas + fake-out).
    Mimic,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LairSubState {
    Travel,
    Build,
    SetTrap,
    LightSleep,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3Pos {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3Pos {
    pub fn distance_to(self, other: Self) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        let dz = self.z - other.z;
        (dx * dx + dy * dy + dz * dz).sqrt()
    }
}

/// Estado de caca unificado de um predador Goatman.
#[derive(Clone, Debug)]
pub struct HuntStateMachine {
    pub phase: HuntPhase,
    pub mood: PredatorMood,
    pub lair_sub: LairSubState,
    pub is_night: bool,
    pub is_blood_hour_phase2: bool,
    pub has_breached_house_this_encounter: bool,
    pub daytime_alert_ticks: u32,
    pub no_sight_ticks: u32,
    pub investigate_total_ticks: u32,
    pub sound_investigate_grace_ticks: u32,
    pub last_known_pos: Option<Vec3Pos>,
}

impl Default for HuntStateMachine {
    fn default() -> Self {
        Self::new(PredatorMood::Stalker)
    }
}

impl HuntStateMachine {
    pub fn new(mood: PredatorMood) -> Self {
        Self {
            phase: HuntPhase::Creep,
            mood,
            lair_sub: LairSubState::Travel,
            is_night: true,
            is_blood_hour_phase2: false,
            has_breached_house_this_encounter: false,
            daytime_alert_ticks: 0,
            no_sight_ticks: 0,
            investigate_total_ticks: 0,
            sound_investigate_grace_ticks: 0,
            last_known_pos: None,
        }
    }

    pub fn is_sleeping_in_lair(&self) -> bool {
        self.phase == HuntPhase::DarkLair && self.lair_sub == LairSubState::LightSleep
    }

    pub fn is_actively_engaged(&self) -> bool {
        matches!(
            self.phase,
            HuntPhase::Stare
                | HuntPhase::Investigate
                | HuntPhase::Chase
                | HuntPhase::WallBreach
                | HuntPhase::HouseRansack
                | HuntPhase::Flee
        )
    }

    pub fn has_pending_sound_investigation(&self) -> bool {
        self.sound_investigate_grace_ticks > 0
    }

    /// Espelha `GoatmanEntity.isPlayerExclusiveFocus()` (cobre noite, Blood Hour, alerta diurno e investigacao ativa!).
    pub fn is_player_exclusive_focus(&self) -> bool {
        self.is_night
            || self.is_blood_hour_phase2
            || self.daytime_alert_ticks > 0
            || self.is_actively_engaged()
            || self.has_pending_sound_investigation()
    }

    /// Travas anti-conflito auditadas: garante que nenhum goal roube o controle no meio de outro.
    pub fn can_transition_to(&self, next: HuntPhase, actively_breaking_block: bool) -> bool {
        // PitEscape nunca rouba controle de invasao, sabotagem, evento ou quebra ativa de parede.
        if next == HuntPhase::PitEscape {
            if matches!(
                self.phase,
                HuntPhase::HouseRansack | HuntPhase::HouseSabotage | HuntPhase::HorrorEvent
            ) || actively_breaking_block
            {
                return false;
            }
        }
        // DarkLair nunca interrompe caca, investigacao de som, sabotagem ou evento de terror.
        if next == HuntPhase::DarkLair {
            if self.is_actively_engaged()
                || self.has_pending_sound_investigation()
                || matches!(self.phase, HuntPhase::HouseSabotage | HuntPhase::HorrorEvent)
                || actively_breaking_block
            {
                return false;
            }
        }
        // HorrorEvent e HouseSabotage sao mutuamente exclusivos e nunca interrompem caca ativa.
        if matches!(next, HuntPhase::HorrorEvent | HuntPhase::HouseSabotage) {
            if self.is_actively_engaged()
                || matches!(
                    self.phase,
                    HuntPhase::HorrorEvent | HuntPhase::HouseSabotage | HuntPhase::Depart
                )
            {
                return false;
            }
        }
        true
    }

    /// Reacao unificada ao ouvir um som do jogador (com suporte a sono leve no covil e integracao com casa).
    /// Retorna `true` se o predador reagiu/mudou de estado.
    pub fn on_sound_heard(
        &mut self,
        sound_pos: Vec3Pos,
        effective_range: f64,
        distance: f64,
        behind_wall: bool,
        real_house_entry_nearby: bool,
    ) -> bool {
        if matches!(self.phase, HuntPhase::HorrorEvent | HuntPhase::HouseSabotage) {
            return false;
        }
        if distance > effective_range {
            return false;
        }

        // Sono leve no covil: sons baixos (<13m efetivos) sao ignorados se estiver >4.0m.
        if self.is_sleeping_in_lair() && !should_wake_sleeping_lair(effective_range, distance) {
            return false;
        }

        if self.phase == HuntPhase::DarkLair {
            self.daytime_alert_ticks = self.daytime_alert_ticks.max(480);
            self.lair_sub = LairSubState::Travel;
        }

        self.last_known_pos = Some(sound_pos);
        self.sound_investigate_grace_ticks = self.sound_investigate_grace_ticks.max(420);

        if self.phase == HuntPhase::Chase {
            self.no_sight_ticks = 0;
            return true;
        }
        if self.phase == HuntPhase::HouseRansack {
            return true;
        }
        if self.phase == HuntPhase::Flee {
            return false;
        }

        // Casa real com porta/janela: passa o bastao para invasao completa (sacudir porta, apagar luzes, revirar baus).
        if behind_wall && real_house_entry_nearby && !self.has_breached_house_this_encounter {
            self.phase = HuntPhase::HouseRansack;
            return true;
        }

        // Parede fechada / bunker / som aberto: investiga e quebra progressivamente ate o local!
        self.phase = if behind_wall {
            HuntPhase::WallBreach
        } else {
            HuntPhase::Investigate
        };
        self.investigate_total_ticks = 0;
        true
    }

    /// Avanca 1 tick dos timers de perseguicao/investigacao, pausando desistencias enquanto quebra parede!
    pub fn tick_timers(&mut self, actively_breaking_block: bool, arrived_clear_spot: bool) {
        if self.daytime_alert_ticks > 0 && !actively_breaking_block {
            self.daytime_alert_ticks -= 1;
        }
        if self.sound_investigate_grace_ticks > 0 && !actively_breaking_block {
            self.sound_investigate_grace_ticks -= 1;
        }

        if actively_breaking_block {
            // Nunca desiste no meio de um arrombamento!
            self.no_sight_ticks = self.no_sight_ticks.saturating_sub(1);
            self.investigate_total_ticks = self.investigate_total_ticks.saturating_sub(1);
            if self.sound_investigate_grace_ticks < 160 {
                self.sound_investigate_grace_ticks = 160;
            }
            return;
        }

        match self.phase {
            HuntPhase::Chase => {
                self.no_sight_ticks += 1;
                if self.no_sight_ticks >= 220 {
                    self.no_sight_ticks = 0;
                    self.sound_investigate_grace_ticks = 0;
                    self.last_known_pos = None;
                    self.phase = HuntPhase::Creep;
                }
            }
            HuntPhase::WallBreach if arrived_clear_spot => {
                // Abriu passagem e entrou -> passa para investigacao silenciosa.
                self.phase = HuntPhase::Investigate;
                self.investigate_total_ticks = 0;
            }
            HuntPhase::Investigate => {
                self.investigate_total_ticks += 1;
                if self.investigate_total_ticks >= 440 {
                    self.investigate_total_ticks = 0;
                    self.sound_investigate_grace_ticks = 0;
                    self.last_known_pos = None;
                    self.phase = HuntPhase::Creep;
                }
            }
            _ => {}
        }
    }
}
