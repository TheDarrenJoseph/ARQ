use crate::map::objects::item_library::{BarByWeight, COIN_GOLD_REGENT};
use crate::map::objects::weapon_library::BladedWeaponType;
use std::sync::LazyLock;
use uuid::Uuid;

use crate::character::equipment::EquipmentSlot;
use crate::map::objects::builder::BlueprintBuilder;
use crate::map::objects::item_builder::ItemBuilder;
use crate::map::objects::item_library::Coin;
use crate::map::objects::item_library::Coin::{BARON, REGENT, SQUIRE};
use crate::map::objects::items::MaterialType::GOLD;
use crate::map::objects::loot::LootScore;
use crate::map::objects::weapon_builder::{WeaponBuilder};
use crate::map::tile::{Colour, Symbol};

const DEFAULT_SYMBOL: Symbol = Symbol {
    character: 'X',
    colour: Colour::White,
};

#[derive(Clone, PartialEq, Debug, Eq)]
pub enum ItemType {
    ITEM,
    CONTAINER,
    WEAPON(Weapon),
    COIN(Coin),
    HEADGEAR,
    TORSO,
    LEGS,
}

#[derive(Clone, PartialEq, Debug, Eq)]
pub struct Weapon {
    pub damage: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MaterialType {
    CLOTH,
    LEATHER,
    WOOD,
    STONE,
    COPPER,
    BRONZE,
    TIN,
    IRON,
    STEEL,
    SILVER,
    GOLD,
    UNKNOWN,
}

impl MaterialType {
    pub fn name(&self) -> String {
        return match self {
            MaterialType::CLOTH => String::from("Cloth"),
            MaterialType::LEATHER => String::from("Leather"),
            MaterialType::WOOD => String::from("Wood"),
            MaterialType::STONE => String::from("Stone"),
            MaterialType::COPPER => String::from("Copper"),
            MaterialType::BRONZE => String::from("Bronze"),
            MaterialType::TIN => String::from("Tin"),
            MaterialType::IRON => String::from("Iron"),
            MaterialType::STEEL => String::from("Steel"),
            MaterialType::SILVER => String::from("Silver"),
            MaterialType::GOLD => String::from("Gold"),
            MaterialType::UNKNOWN => String::from("Unknown"),
        };
    }

    /* Simplified Density in grams per cm^3 (Centimeter cubed)
     * Methodology for calculating these using kg/m3 values e.g
     * https://en.wikipedia.org/wiki/Steel
     * Upper steel density 8050 kg/m3 = 8.05 g/cm3 so dividing general kg/m3 values by 1000
     * 8050/1000 = 8.05, half-up leaves us 8
     */
    pub fn density_grams_cm3(&self) -> i32 {
        return match self {
            MaterialType::CLOTH => 2,
            MaterialType::LEATHER => 2,
            MaterialType::WOOD => 1,
            MaterialType::STONE => {
                3 // Based on Basalt 2.9 g/cm3
            }
            MaterialType::COPPER => {
                // Pure Copper is 8.935 g/cm, but we're rounding here for simplicity
                9
            },
            MaterialType::BRONZE => 9,
            MaterialType::TIN => 7,
            MaterialType::IRON => 8,
            MaterialType::STEEL => 8,
            MaterialType::SILVER => 10,
            MaterialType::GOLD => 19,
            MaterialType::UNKNOWN => 1,
        };
    }

    pub fn value_per_kg_in_squires(&self) -> u32 {
        return match self {
            // --- Very abundant materials ---
            // worth almost nothing so their value is just a small amount of squires
            MaterialType::STONE => 1,
            MaterialType::WOOD => 2,
            // --- Harvested / Crafted Materials ---
            // 36 Squires means 3 Barons per KG (36/12)
            MaterialType::CLOTH => 36,
            // 48 Squires means 4 Barons per KG (48/12)
            MaterialType::LEATHER => 48,
            // --- METALS --- Metals generally are higher value
            // 144 Squires (12 Barons)
            MaterialType::TIN => 144,
            MaterialType::BRONZE => {
                let tin_price_squires = MaterialType::TIN.value_per_kg_in_squires();
                let copper_price_squires = MaterialType::COPPER.value_per_kg_in_squires();
                // Basic 90% copper, 10% tin Bronze (9:1 copper-tin)
                (copper_price_squires * 9 + tin_price_squires) / 10
            },
            // 180 Squires (15 Barons)
            MaterialType::IRON => 180,
            // 240 Squires (1 Regent - Steel is our most expensive single material so far)
            MaterialType::STEEL => 240,
            // These are tied to their coin values
            MaterialType::COPPER => SQUIRE.value_per_kg_in_squires(self),
            MaterialType::SILVER => BARON.value_per_kg_in_squires(self),
            MaterialType::GOLD => REGENT.value_per_kg_in_squires(self),
            MaterialType::UNKNOWN => 0
        };
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ItemForm {
    COIN(Coin),
    BAR(BarByWeight),
    BLADED(BladedWeaponType),
    OTHER(String),
}

impl ItemForm {
    pub fn name(self) -> String {
        return match self {
            ItemForm::COIN(c) => String::from("Coin"),
            ItemForm::BAR(b) => String::from("Bar"),
            ItemForm::BLADED(_sword_type) => String::from("Sword"),
            ItemForm::OTHER(description) => description,
        };
    }
}

pub struct Dimensions {
    pub(crate) height_cm: f32,
    pub(crate) width_cm: f32,
    pub(crate) length_cm: f32,
}

impl Dimensions {
    pub fn area(&self) -> f32 {
        self.height_cm * self.width_cm * self.length_cm
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub(super) id: Uuid,
    pub item_type: ItemType,
    pub item_form: ItemForm,
    pub material_type: MaterialType,
    // Future TODO add Dimensions once we have standardised item building
    pub name: String,
    pub symbol: Symbol,
    pub weight_in_kgs: f32, // weight in Kilograms
    pub value_in_squires: u32, // value in copper squired
    pub equipment_slot: Option<EquipmentSlot>,
}

impl Item {
    pub fn get_id(&self) -> Uuid {
        self.id
    }
    pub fn get_name(&self) -> String {
        // In some cases / simple items such as "Gold Bar" or "Steel Sword" we can determine a default name purely by item details
        // In these cases, we don't expect a custom item name to be set
        if self.name.is_empty() {
            self.get_default_name()
        } else {
            self.name.clone()
        }
    }

    pub fn get_type(&self) -> &ItemType {
        &self.item_type
    }

    pub fn get_form(&self) -> &ItemForm {
        &self.item_form
    }

    pub fn get_default_name(&self) -> String {
        format!(
            "{} {}",
            self.material_type.clone().name(),
            self.item_form.clone().name()
        )
    }

    pub fn set_name(&mut self, name: String) {
        self.name = name;
    }

    pub fn get_weight_kgs(&self) -> f32 {
        self.weight_in_kgs.clone()
    }
    pub fn get_weight_grams(&self) -> f32 {
        self.weight_in_kgs.clone() * 1000.0
    }
    pub fn get_value_in_squires(&self) -> u32 {
        self.value_in_squires.clone()
    }
    pub fn describe_loot_value(&self) -> String {
        LootScore {
            value_in_squires: self.value_in_squires,
        }.describe_summarised()
    }

    pub fn is_container(&self) -> bool {
        self.item_type == ItemType::CONTAINER
    }
    pub fn is_equipped(&self) -> bool {
        self.equipment_slot.is_some()
    }
    pub fn id_equals(&self, other: &Item) -> bool {
        // Use string for easy debugging
        let self_id = self.id.to_string();
        let other_id = other.id.to_string();
        self_id == other_id
    }

    pub fn set_equipment_slot(&mut self, slot: Option<EquipmentSlot>) {
        self.equipment_slot = slot
    }

    pub fn get_equipment_slot(&self) -> Option<EquipmentSlot> {
        self.equipment_slot.clone()
    }

    pub fn unequip(&mut self) {
        self.equipment_slot = None;
    }
}

impl Item {
    /*
       Builds a true item of the type ItemType::ITEM additional defaults e.g:
        UNKNOWN material type
    */
    pub fn with_defaults(name: String, weight: f32, value: u32) -> Item {
        Item {
            id: Uuid::new_v4(),
            item_type: ItemType::ITEM,
            item_form: ItemForm::OTHER(name.clone()),
            material_type: MaterialType::UNKNOWN,
            name,
            symbol: DEFAULT_SYMBOL,
            weight_in_kgs: weight,
            value_in_squires: value,
            equipment_slot: None,
        }
    }

    /*
       Builds a true item of the type ItemType::ITEM
    */
    pub fn new(
        id: Uuid,
        name: String,
        material_type: MaterialType,
        symbol: char,
        weight: f32,
        value: u32,
    ) -> Item {
        Item {
            id,
            item_type: ItemType::ITEM,
            item_form: ItemForm::OTHER(name.clone()),
            material_type,
            name,
            symbol: Symbol::new(symbol, Colour::White),
            weight_in_kgs: weight,
            value_in_squires: value,
            equipment_slot: None,
        }
    }

    pub fn new_with_form(
        id: Uuid,
        name: String,
        material_type: MaterialType,
        item_form: ItemForm,
        symbol: char,
        weight: f32,
        value: u32,
    ) -> Item {
        Item {
            id,
            item_type: ItemType::ITEM,
            item_form,
            material_type,
            name,
            symbol: Symbol::new(symbol, Colour::White),
            weight_in_kgs: weight,
            value_in_squires: value,
            equipment_slot: None,
        }
    }

    /*
     Builds an Item with the type of ItemType::CONTAINER,
    */
    pub fn container_item(id: Uuid, name: String, symbol: char, weight: f32, value: u32) -> Item {
        Item {
            id,
            item_type: ItemType::CONTAINER,
            item_form: ItemForm::OTHER(name.clone()),
            material_type: MaterialType::UNKNOWN,
            name,
            symbol: Symbol::new(symbol, Colour::White),
            weight_in_kgs: weight,
            value_in_squires: value,
            equipment_slot: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use crate::map::objects::items;
    use crate::map::objects::items::{Item, MaterialType};
    use crate::map::tile::Colour;

    #[test]
    fn test_build_item() {
        let id = Uuid::new_v4();
        let item = Item::new(
            id,
            "Test Item".to_owned(),
            MaterialType::UNKNOWN,
            'X',
            1.0,
            1,
        );
        assert_eq!(id, item.get_id());
        assert_eq!(items::ItemType::ITEM, item.item_type);
        assert_eq!("Test Item", item.name);
        assert_eq!('X', item.symbol.character);
        assert_eq!(Colour::White, item.symbol.colour);
        assert_eq!(1.0, item.weight_in_kgs);
        assert_eq!(1, item.value_in_squires);
    }

    #[test]
    fn test_build_container() {
        let id = Uuid::new_v4();
        let item = Item::container_item(id, "Test Container".to_owned(), 'X', 1.0, 1);

        assert_eq!(id, item.get_id());
        assert_eq!(items::ItemType::CONTAINER, item.item_type);
        assert_eq!("Test Container", item.name);
        assert_eq!('X', item.symbol.character);
        assert_eq!(Colour::White, item.symbol.colour);
        assert_eq!(1.0, item.weight_in_kgs);
        assert_eq!(1, item.value_in_squires);
    }
}
