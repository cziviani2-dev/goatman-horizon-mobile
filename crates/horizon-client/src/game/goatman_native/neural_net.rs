//! Rede Neural Hibrida do predador (MLP 12 -> 16 (tanh) -> 6 (softmax)) em Rust puro.
//! Porte direto de `PredatorNeuralNet.java`:
//! - Pre-treinada com instinto base calibrado para ja nascer inteligente na Noite 1.
//! - Aprende online via backpropagation com recompensa/punicao real.

pub const INPUT_SIZE: usize = 12;
pub const HIDDEN_SIZE: usize = 16;
pub const OUTPUT_SIZE: usize = 6;

const LEARNING_RATE: f64 = 0.14;
const SOFTMAX_TEMP: f64 = 0.75;
const WEIGHT_CLAMP: f64 = 3.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Tactic {
    DirectChase = 0,
    SilentStalk = 1,
    AnimalMimic = 2,
    FakeRetreatAmbush = 3,
    PsychologicalTerror = 4,
    SoundHunt = 5,
}

impl Tactic {
    pub const ALL: [Tactic; OUTPUT_SIZE] = [
        Tactic::DirectChase,
        Tactic::SilentStalk,
        Tactic::AnimalMimic,
        Tactic::FakeRetreatAmbush,
        Tactic::PsychologicalTerror,
        Tactic::SoundHunt,
    ];

    pub fn from_index(idx: usize) -> Self {
        Self::ALL[idx.min(OUTPUT_SIZE - 1)]
    }

    pub fn name(self) -> &'static str {
        match self {
            Tactic::DirectChase => "ATAQUE DIRETO",
            Tactic::SilentStalk => "ESPREITA / FLANQUEIO",
            Tactic::AnimalMimic => "DISFARCE DE ANIMAL",
            Tactic::FakeRetreatAmbush => "FALSO RECUO + EMBOSCADA",
            Tactic::PsychologicalTerror => "TERROR PSICOLOGICO",
            Tactic::SoundHunt => "CACA POR SOM",
        }
    }
}

/// Entradas normalizadas [0.0, 1.0] para o cerebro do Goatman.
#[derive(Clone, Copy, Debug, Default)]
pub struct BrainInputs {
    pub is_night: f64,
    pub dist_norm: f64,
    pub player_indoors: f64,
    pub player_elevated: f64,
    pub player_crouching: f64,
    pub player_armed: f64,
    pub player_looking_at_me: f64,
    pub animals_nearby: f64,
    pub disguise_ready: f64,
    pub my_health_ratio: f64,
    pub player_stealth_habit: f64,
    pub player_kite_habit: f64,
}

impl BrainInputs {
    pub fn as_array(&self) -> [f64; INPUT_SIZE] {
        [
            self.is_night,
            self.dist_norm,
            self.player_indoors,
            self.player_elevated,
            self.player_crouching,
            self.player_armed,
            self.player_looking_at_me,
            self.animals_nearby,
            self.disguise_ready,
            self.my_health_ratio,
            self.player_stealth_habit,
            self.player_kite_habit,
        ]
    }
}

/// Gerador deterministico simples (xorshift64) para inicializar pesos sem dependencias externas.
struct SimpleRng(u64);
impl SimpleRng {
    fn next_f64(&mut self) -> f64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        ((x >> 11) as f64) / ((1u64 << 53) as f64)
    }
}

#[derive(Clone, Debug)]
pub struct PredatorNeuralNet {
    w1: [[f64; INPUT_SIZE]; HIDDEN_SIZE],
    b1: [f64; HIDDEN_SIZE],
    w2: [[f64; HIDDEN_SIZE]; OUTPUT_SIZE],
    b2: [f64; OUTPUT_SIZE],
}

impl Default for PredatorNeuralNet {
    fn default() -> Self {
        Self::new()
    }
}

impl PredatorNeuralNet {
    pub fn new() -> Self {
        let mut net = Self {
            w1: [[0.0; INPUT_SIZE]; HIDDEN_SIZE],
            b1: [0.0; HIDDEN_SIZE],
            w2: [[0.0; HIDDEN_SIZE]; OUTPUT_SIZE],
            b2: [0.0; OUTPUT_SIZE],
        };
        net.init_base_instinct_weights();
        net
    }

    pub fn init_base_instinct_weights(&mut self) {
        let mut rng = SimpleRng(133_742);
        for h in 0..HIDDEN_SIZE {
            for i in 0..INPUT_SIZE {
                self.w1[h][i] = (rng.next_f64() - 0.5) * 0.12;
            }
            self.b1[h] = 0.0;
        }
        for o in 0..OUTPUT_SIZE {
            for h in 0..HIDDEN_SIZE {
                self.w2[o][h] = (rng.next_f64() - 0.5) * 0.12;
            }
            self.b2[o] = 0.0;
        }

        // H0: Pressao direta de perto / alvo desprevenido
        self.w1[0][1] = -1.2;
        self.w1[0][5] = -0.5;
        self.w1[0][9] = 0.9;
        self.w1[0][11] = -0.6;
        self.w2[Tactic::DirectChase as usize][0] = 1.1;

        // H1: Noite + jogador desatento -> espreita silenciosa
        self.w1[1][0] = 0.9;
        self.w1[1][6] = -0.9;
        self.w1[1][1] = 0.5;
        self.w2[Tactic::SilentStalk as usize][1] = 1.0;

        // H2: Jogador esperto/armado + animais perto + disfarce pronto -> DISFARCE DE ANIMAL
        self.w1[2][7] = 1.1;
        self.w1[2][8] = 1.1;
        self.w1[2][10] = 0.8;
        self.w1[2][11] = 0.9;
        self.w1[2][5] = 0.6;
        self.w2[Tactic::AnimalMimic as usize][2] = 1.25;

        // H3: Jogador armado / vida baixa / encarando -> FALSO RECUO + EMBOSCADA
        self.w1[3][5] = 1.0;
        self.w1[3][9] = -1.1;
        self.w1[3][6] = 0.8;
        self.w1[3][11] = 0.7;
        self.w2[Tactic::FakeRetreatAmbush as usize][3] = 1.15;

        // H4: Noite + jogador em casa ou encarando a distancia -> TERROR PSICOLOGICO
        self.w1[4][0] = 1.0;
        self.w1[4][2] = 1.1;
        self.w1[4][6] = 0.7;
        self.w1[4][1] = 0.5;
        self.w2[Tactic::PsychologicalTerror as usize][4] = 1.15;

        // H5: Jogador furtivo/escondido/em abrigo -> CACA POR SOM
        self.w1[5][4] = 0.9;
        self.w1[5][2] = 0.8;
        self.w1[5][10] = 1.0;
        self.w1[5][3] = 0.5;
        self.w2[Tactic::SoundHunt as usize][5] = 1.1;

        self.b2[Tactic::DirectChase as usize] = 0.15;
        self.b2[Tactic::SilentStalk as usize] = 0.20;
        self.b2[Tactic::AnimalMimic as usize] = -0.35;
        self.b2[Tactic::FakeRetreatAmbush as usize] = -0.05;
        self.b2[Tactic::PsychologicalTerror as usize] = 0.10;
        self.b2[Tactic::SoundHunt as usize] = 0.05;
    }

    fn forward_hidden(&self, inputs: &[f64; INPUT_SIZE]) -> [f64; HIDDEN_SIZE] {
        let mut hidden = [0.0; HIDDEN_SIZE];
        for h in 0..HIDDEN_SIZE {
            let mut sum = self.b1[h];
            for i in 0..INPUT_SIZE {
                sum += self.w1[h][i] * inputs[i];
            }
            hidden[h] = sum.tanh();
        }
        hidden
    }

    pub fn forward_logits(&self, inputs: &[f64; INPUT_SIZE]) -> [f64; OUTPUT_SIZE] {
        let hidden = self.forward_hidden(inputs);
        let mut out = [0.0; OUTPUT_SIZE];
        for o in 0..OUTPUT_SIZE {
            let mut sum = self.b2[o];
            for h in 0..HIDDEN_SIZE {
                sum += self.w2[o][h] * hidden[h];
            }
            out[o] = sum;
        }
        out
    }

    pub fn probabilities(&self, inputs: &BrainInputs) -> [f64; OUTPUT_SIZE] {
        let arr = inputs.as_array();
        let logits = self.forward_logits(&arr);
        let max_logit = logits.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let mut probs = [0.0; OUTPUT_SIZE];
        let mut sum = 0.0;
        for o in 0..OUTPUT_SIZE {
            let e = ((logits[o] - max_logit) / SOFTMAX_TEMP).exp();
            probs[o] = e;
            sum += e;
        }
        if sum > 0.0 {
            for p in &mut probs {
                *p /= sum;
            }
        }
        probs
    }

    pub fn best_tactic(&self, inputs: &BrainInputs) -> Tactic {
        let probs = self.probabilities(inputs);
        let mut best_idx = 0;
        let mut best_val = probs[0];
        for o in 1..OUTPUT_SIZE {
            if probs[o] > best_val {
                best_val = probs[o];
                best_idx = o;
            }
        }
        Tactic::from_index(best_idx)
    }

    /// Backpropagation online (policy-gradient simplificado) com recompensa em [-1.0, +1.0].
    pub fn train(&mut self, inputs: &BrainInputs, chosen: Tactic, reward: f64) {
        let r = reward.clamp(-1.0, 1.0);
        if r.abs() < 1e-4 {
            return;
        }
        let arr = inputs.as_array();
        let hidden = self.forward_hidden(&arr);
        let probs = self.probabilities(inputs);
        let chosen_idx = chosen as usize;

        let mut d_out = [0.0; OUTPUT_SIZE];
        for o in 0..OUTPUT_SIZE {
            let target = if o == chosen_idx { 1.0 } else { 0.0 };
            d_out[o] = r * (target - probs[o]);
        }

        let mut d_hidden = [0.0; HIDDEN_SIZE];
        for h in 0..HIDDEN_SIZE {
            let mut back = 0.0;
            for o in 0..OUTPUT_SIZE {
                back += d_out[o] * self.w2[o][h];
            }
            let tanh_deriv = 1.0 - hidden[h] * hidden[h];
            d_hidden[h] = back * tanh_deriv;
        }

        for o in 0..OUTPUT_SIZE {
            self.b2[o] = (self.b2[o] + LEARNING_RATE * d_out[o]).clamp(-WEIGHT_CLAMP, WEIGHT_CLAMP);
            for h in 0..HIDDEN_SIZE {
                self.w2[o][h] = (self.w2[o][h] + LEARNING_RATE * d_out[o] * hidden[h])
                    .clamp(-WEIGHT_CLAMP, WEIGHT_CLAMP);
            }
        }
        for h in 0..HIDDEN_SIZE {
            self.b1[h] =
                (self.b1[h] + LEARNING_RATE * d_hidden[h]).clamp(-WEIGHT_CLAMP, WEIGHT_CLAMP);
            for i in 0..INPUT_SIZE {
                self.w1[h][i] = (self.w1[h][i] + LEARNING_RATE * d_hidden[h] * arr[i])
                    .clamp(-WEIGHT_CLAMP, WEIGHT_CLAMP);
            }
        }
    }
}
