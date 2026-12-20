//! Planejador de sabotagem furtiva em casas do jogador ("Ele esteve aqui").
//! Porte de `GoatmanHouseSabotageGoal.java` / `GoatmanHouseSabotageManager.java`.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SabotagePhase {
    Idle,
    Approach,
    Act,
    CaughtStare,
    SlipAway,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SabotageAction {
    ExtinguishTorch,
    LeaveDoorAjar,
    OpenAndRummageChest,
    PlaceBloodMark,
    PlaceBoneWarning,
    SnuffCampfire,
    BreakSinglePane,
}

#[derive(Clone, Debug)]
pub struct SabotagePlan {
    pub phase: SabotagePhase,
    pub actions: Vec<SabotageAction>,
    pub index: usize,
    pub stare_ticks: u32,
}

impl Default for SabotagePlan {
    fn default() -> Self {
        Self::new()
    }
}

impl SabotagePlan {
    pub fn new() -> Self {
        Self {
            phase: SabotagePhase::Idle,
            actions: Vec::new(),
            index: 0,
            stare_ticks: 0,
        }
    }

    pub fn is_active(&self) -> bool {
        self.phase != SabotagePhase::Idle
    }

    pub fn start(&mut self, actions: Vec<SabotageAction>) {
        if actions.is_empty() {
            return;
        }
        self.actions = actions;
        self.index = 0;
        self.stare_ticks = 0;
        self.phase = SabotagePhase::Approach;
    }

    pub fn next_action(&mut self) -> Option<SabotageAction> {
        let act = self.actions.get(self.index).copied()?;
        self.index += 1;
        if self.index >= self.actions.len() {
            self.phase = SabotagePhase::SlipAway;
        }
        Some(act)
    }

    /// Se o dono flagrar o Goatman olhando diretamente a <11m, congela encarando ~0.6s (12t) antes de fugir!
    pub fn on_caught_by_owner(&mut self) {
        if matches!(self.phase, SabotagePhase::Approach | SabotagePhase::Act) {
            self.phase = SabotagePhase::CaughtStare;
            self.stare_ticks = 12;
        }
    }

    pub fn finish(&mut self) {
        self.phase = SabotagePhase::Idle;
        self.actions.clear();
        self.index = 0;
        self.stare_ticks = 0;
    }
}
