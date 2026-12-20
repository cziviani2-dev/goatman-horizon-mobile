//! Registro dos 7 diarios de lore encontrados nas estruturas do mod.
//! Porte de `GoatmanItems.java` / `GoatmanLoreRegistry.java`.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiaryRarity {
    Uncommon,
    Rare,
    Epic,
}

#[derive(Clone, Copy, Debug)]
pub struct LoreDiary {
    pub number: u8,
    pub item_id: &'static str,
    pub rarity: DiaryRarity,
    pub found_in: &'static str,
}

pub const LORE_DIARIES: [LoreDiary; 7] = [
    LoreDiary {
        number: 1,
        item_id: "goatman:lore_diary_1",
        rarity: DiaryRarity::Uncommon,
        found_in: "watchtower",
    },
    LoreDiary {
        number: 2,
        item_id: "goatman:lore_diary_2",
        rarity: DiaryRarity::Uncommon,
        found_in: "watchtower",
    },
    LoreDiary {
        number: 3,
        item_id: "goatman:lore_diary_3",
        rarity: DiaryRarity::Uncommon,
        found_in: "abandoned_chapel",
    },
    LoreDiary {
        number: 4,
        item_id: "goatman:lore_diary_4",
        rarity: DiaryRarity::Uncommon,
        found_in: "radio_station",
    },
    LoreDiary {
        number: 5,
        item_id: "goatman:lore_diary_5",
        rarity: DiaryRarity::Uncommon,
        found_in: "radio_station",
    },
    LoreDiary {
        number: 6,
        item_id: "goatman:lore_diary_6",
        rarity: DiaryRarity::Rare,
        found_in: "medical_post",
    },
    LoreDiary {
        number: 7,
        item_id: "goatman:lore_diary_7",
        rarity: DiaryRarity::Epic,
        found_in: "containment_bunker",
    },
];

pub fn get_diary(number: u8) -> Option<&'static LoreDiary> {
    LORE_DIARIES.iter().find(|d| d.number == number)
}
