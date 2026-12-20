//! Especificacoes nativas das 5 armas de **Goatman Weapons (SW500 Pack)**.

#[derive(Clone, Copy, Debug)]
pub struct WeaponSpec {
    pub id: &'static str,
    pub display_name: &'static str,
    pub ammo_id: &'static str,
    pub damage: f32,
    pub mag_size: u16,
    /// Alcance base do tiro em blocos (alimenta a audicao com eco do Goatman).
    pub noise_range_blocks: f64,
    pub reload_tactical_ms: u32,
    pub reload_empty_ms: u32,
}

pub const WEAPONS: [WeaponSpec; 5] = [
    WeaponSpec {
        id: "goatman_weapons:uzi",
        display_name: "IMI UZI",
        ammo_id: "goatman_weapons:9mm",
        damage: 5.5,
        mag_size: 32,
        noise_range_blocks: 46.0,
        reload_tactical_ms: 2450,
        reload_empty_ms: 3350,
    },
    WeaponSpec {
        id: "goatman_weapons:parafal",
        display_name: "IMBEL M964A1 ParaFAL",
        ammo_id: "goatman_weapons:762x51",
        damage: 14.0,
        mag_size: 20,
        noise_range_blocks: 64.0,
        reload_tactical_ms: 2600,
        reload_empty_ms: 3400,
    },
    WeaponSpec {
        id: "goatman_weapons:ak47_eco",
        display_name: "AK-47 Eco",
        ammo_id: "goatman_weapons:762x39",
        damage: 11.5,
        mag_size: 30,
        noise_range_blocks: 60.0,
        reload_tactical_ms: 2500,
        reload_empty_ms: 3200,
    },
    WeaponSpec {
        id: "goatman_weapons:mas1892",
        display_name: "MAS 1892",
        ammo_id: "goatman_weapons:8mm_lebel",
        damage: 13.0,
        mag_size: 6,
        noise_range_blocks: 56.0,
        reload_tactical_ms: 2800,
        reload_empty_ms: 3500,
    },
    WeaponSpec {
        id: "goatman_weapons:sw500",
        display_name: "S&W .500 Magnum",
        ammo_id: "goatman_weapons:500mag",
        damage: 22.0,
        mag_size: 5,
        noise_range_blocks: 68.0,
        reload_tactical_ms: 2900,
        reload_empty_ms: 3600,
    },
];

pub const MAX_SHOT_NOISE_RANGE: f64 = 68.0;
