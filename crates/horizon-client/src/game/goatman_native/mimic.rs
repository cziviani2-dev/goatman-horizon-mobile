//! Sistema de mimica de voz e frases psicologicas do Goatman.
//! Porte direto de `GoatmanMimicManager.java` (sem dependencias externas).

use super::config::GoatmanConfig;
use std::collections::HashMap;

/// Limite aproximado de 15 segundos de audio PCM 16kHz 16-bit mono.
pub const MAX_VOICE_PROFILE_BYTES: usize = 16_000 * 2 * 15;

pub const MULTIPLAYER_LURE_PHRASES: &[&str] = &[
    "Ei %NAME%, corre aqui rapido!",
    "Achei uma caverna cheia de ferro e diamante aqui, vem ver!",
    "Socorro, cai num buraco fundo! Nao consigo subir!",
    "%NAME%, onde voce ta? Vem ca me ajudar!",
    "Tem algum bicho estranho me seguindo nas arvores... corre!",
    "Achei um bau secreto aqui perto, vem ver!",
    "Vem aqui me dar tochas, acabou a minha luz!",
    "Voce ouviu esse barulho? Vem aqui rapido!",
    "Onde voce foi parar? To aqui perto de voce!",
];

pub const SINGLEPLAYER_SPOOK_PHRASES: &[&str] = &[
    "%NAME%... vem aqui...",
    "Eu to te vendo...",
    "Nao olha pra tras...",
    "Achei voce...",
    "Corre...",
    "Socorro... ta escuro aqui...",
    "Voce nao pode fugir...",
];

#[derive(Default, Debug)]
pub struct MimicManager {
    voice_samples: HashMap<String, Vec<u8>>,
    last_mimic_ms: u64,
    phrase_cursor: usize,
}

impl MimicManager {
    pub fn new() -> Self {
        Self::default()
    }

    /// Acumula amostras de voz do jogador ate 15s (descarta dados muito curtos <1KB).
    pub fn register_voice_sample(&mut self, player_id: impl Into<String>, chunk: &[u8]) -> bool {
        if chunk.len() < 1000 {
            return false;
        }
        let buf = self.voice_samples.entry(player_id.into()).or_default();
        let remaining = MAX_VOICE_PROFILE_BYTES.saturating_sub(buf.len());
        if remaining == 0 {
            return false;
        }
        let take = chunk.len().min(remaining);
        buf.extend_from_slice(&chunk[..take]);
        true
    }

    pub fn sample_len(&self, player_id: &str) -> usize {
        self.voice_samples.get(player_id).map_or(0, Vec::len)
    }

    /// Tenta escolher uma frase de isca/terror respeitando `voice_mimic_enabled` e cooldown.
    pub fn try_pick_phrase(
        &mut self,
        target_name: &str,
        multiplayer: bool,
        now_ms: u64,
        cfg: &GoatmanConfig,
    ) -> Option<String> {
        if !cfg.voice_mimic_enabled {
            return None;
        }
        if self.last_mimic_ms != 0
            && now_ms.saturating_sub(self.last_mimic_ms) < cfg.voice_mimic_cooldown_ms()
        {
            return None;
        }
        self.last_mimic_ms = now_ms;

        let list = if multiplayer {
            MULTIPLAYER_LURE_PHRASES
        } else {
            SINGLEPLAYER_SPOOK_PHRASES
        };
        let template = list[self.phrase_cursor % list.len()];
        self.phrase_cursor = self.phrase_cursor.wrapping_add(1);
        Some(template.replace("%NAME%", target_name))
    }
}
