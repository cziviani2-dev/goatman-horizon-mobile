//! Seletor de estrategia de fuga de buracos e casas fechadas (WALL_BREACH primeiro!).
//! Porte direto de `GoatmanPitEscapeGoal.java`.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EscapeMode {
    None,
    /// Arromba parede fina horizontal na direcao do som/alvo (nunca quebra o teto!).
    WallBreach,
    /// Salto balistico (1..=4 blocos com arco livre).
    Vault,
    /// Escalada vertical com garras (5..=18 blocos).
    Climb,
    /// Buraco fundo tampado por cima ou alvo bem acima: cava diagonal para cima.
    Carve,
}

#[derive(Clone, Copy, Debug)]
pub struct EscapeContext {
    pub walled_sides: u8,
    pub overhead_blocked: bool,
    pub thin_wall_available: bool,
    pub goal_above_by: f64,
    pub ledge_dy: Option<i32>,
    pub clear_vault_arc: bool,
    pub climb_stall_ticks: u32,
}

pub fn choose_escape_mode(ctx: EscapeContext) -> EscapeMode {
    let goal_far_above = ctx.goal_above_by >= 2.4;

    // 1. Parede fina no mesmo nivel -> sempre arromba horizontalmente, nunca o teto!
    if !goal_far_above && ctx.thin_wall_available && (ctx.walled_sides >= 1 || ctx.climb_stall_ticks >= 20) {
        return EscapeMode::WallBreach;
    }

    // 2. Escalada travada sem parede fina -> cava diagonal.
    if ctx.climb_stall_ticks >= 20 {
        return EscapeMode::Carve;
    }

    if ctx.walled_sides < 2 && !goal_far_above {
        return EscapeMode::None;
    }

    if let Some(dy) = ctx.ledge_dy {
        if ctx.overhead_blocked {
            return EscapeMode::Carve;
        }
        if (1..=4).contains(&dy) && ctx.clear_vault_arc {
            return EscapeMode::Vault;
        }
        return EscapeMode::Climb;
    }

    EscapeMode::Carve
}
