use std::f32::consts::PI;
use std::sync::LazyLock;
use crate::map::objects::item_builder::ItemBlueprint;
use crate::map::objects::items::{Dimensions, ItemForm, MaterialType};
use crate::map::tile::{Colour, Symbol};

#[derive(Clone, PartialEq, Debug, Eq)]
pub enum Coin {
    // Our coins are based on pre-decimal UK currency
    // Pound (£) -> Gold Regent (R)
    // Shilling (s) -> Silver Baron (b)
    // Penny (d) -> Copper Squire (s)
    // --- Pre-decimal conversions
    // 1 Pound (£) = 20 Shillings (s) = 240 Pence (d)
    // 1 Shilling (s) = 12 Pence (d)
    // --- ARQ currency conversions
    // 1 Regent (R) = 20 Barons (b) = 240 Squires (s)
    // 1 Baron (b) = 12 Squires (s)
    REGENT, // equivalent to real gold sovereigns
    BARON, // equivalent to silver shilling
    SQUIRE // equivalent to copper penny
}

impl Coin {
    pub fn name(&self) -> String {
        return match self {
            Coin::REGENT => String::from("Regent"),
            Coin::BARON => String::from("Baron"),
            Coin::SQUIRE => String::from("Squire"),
        };
    }

    pub fn coin_symbol(&self) -> Symbol {
        return match self {
            Coin::REGENT => Symbol {
                character: 'R',
                colour: Colour::White,
            },
            Coin::BARON => Symbol {
                character: 'b',
                colour: Colour::White,
            },
            Coin::SQUIRE => Symbol {
                character: 's',
                colour: Colour::White,
            },
        };
    }

    pub fn value_in_squires(&self) -> u32 {
        return match self {
            Coin::REGENT => 240,
            Coin::BARON => 12,
            Coin::SQUIRE => 1,
        };
    }

    pub fn dimensions_cm(&self) -> Dimensions {
        return match self {
            Coin::REGENT => {
                Dimensions {
                    height_cm: 0.152, // ~1.52mm coin thickness
                    width_cm: 2.2,  // ~22mm coin diameter
                    length_cm: 2.2,
                }
            },
            Coin::BARON => {
                Dimensions {
                    height_cm: 0.124, // ~1.24mm coin thickness
                    width_cm: 2.36,  // ~23.6mm coin diameter
                    length_cm: 2.36,
                }
            }
            Coin::SQUIRE => {
                Dimensions {
                    height_cm: 0.142, // ~1.24mm coin thickness
                    width_cm: 3.1,  // ~31mm coin diameter
                    length_cm: 3.1,
                }
            }
        };
    }

    pub fn weight_kgs(&self, material_type: &MaterialType) -> f32 {
        self.weight_grams(material_type) / 1000.0
    }

    pub fn weight_grams(&self, material_type: &MaterialType) -> f32 {
        let dimensions_cm = self.dimensions_cm();
        let density_grams_cm3 = material_type.density_grams_cm3();

        // Calculate cylindrical volume
        let radius = dimensions_cm.width_cm / 2.0;
        let volume_cm3 = PI * radius.powi(2) * dimensions_cm.height_cm;
        density_grams_cm3 as f32 * volume_cm3
    }

    pub fn value_per_kg_in_squires(&self, material_type: &MaterialType) -> u32 {
        let one_coin_weight = self.weight_grams(material_type);
        let one_coin_value = self.value_in_squires();
        let coins_per_kg = 1000.0 / one_coin_weight;
        let value_per_kg = coins_per_kg * one_coin_value as f32;
        value_per_kg.round() as u32
    }
}

#[derive(Clone, PartialEq, Debug, Eq)]
pub enum BarByWeight {
    KILO, // 1KG
    HALF,  // 500g
    QUARTER // 250g
}

pub static COIN_GOLD_REGENT: LazyLock<ItemBlueprint> = LazyLock::new(|| {
   ItemBlueprint::new_predefined(
       MaterialType::GOLD,
       ItemForm::COIN(
           Coin::REGENT
       )
   )
});

impl BarByWeight {
    pub fn name(&self) -> String {
        return match self {
            BarByWeight::KILO => String::from("Large"),
            BarByWeight::HALF => String::from("Medium"),
            BarByWeight::QUARTER => String::from("Small"),
        };
    }

    pub fn symbol(&self) -> Symbol {
        Symbol {
            character: '=',
            colour: Colour::White,
        }
    }
    pub fn weight_grams(&self) -> u32 {
        return match self {
            BarByWeight::KILO => {
                1000
            },
            BarByWeight::HALF => {
                500
            },
            BarByWeight::QUARTER => {
                250
            }
        };
    }

    pub fn value_in_squires(&self, material_type: &MaterialType) -> u32 {
        let value_by_weight = material_type.value_per_kg_in_squires();
        return match self {
            BarByWeight::KILO => {
                value_by_weight * 1
            },
            BarByWeight::HALF => {
                value_by_weight / 2
            },
            BarByWeight::QUARTER => {
                value_by_weight / 4
            }
        };
    }

    pub fn dimensions_cm(&self, material_type: &MaterialType) -> Dimensions {
        // Size ratio for bars is 12:5:1 (length, width, height)
        let ratio = (12 * 5 * 1) as f32;
        let density = material_type.density_grams_cm3() as f32;

        let weight_grams = self.weight_grams();
        let volume_cm3 = weight_grams as f32 / density;

        // Height is the base unit (1) of our ratio
        // so we can calculate the rest by multiplying it once we have it
        // We calculate Volume via (Volume = 12h x 5h x h = 60h³)
        // So we can determine height by cube root ∛(volume / 60)
        let height_cm = (volume_cm3 / ratio).cbrt();
        Dimensions {
            height_cm,
            width_cm: height_cm * 5.0,
            length_cm: height_cm * 12.0,
        }
    }
}

pub static COIN_SILVER_BARON : LazyLock<ItemBlueprint> = LazyLock::new(|| {
    ItemBlueprint::new_predefined(
        MaterialType::SILVER,
        ItemForm::COIN(
            Coin::BARON
        )
    )
});

pub static COIN_COPPER_SQUIRE : LazyLock<ItemBlueprint> = LazyLock::new(|| {
    ItemBlueprint::new_predefined(
        MaterialType::COPPER,
        ItemForm::COIN(
            Coin::SQUIRE
        )
    )
});

pub static BAR_KILO_BRONZE: LazyLock<ItemBlueprint> = LazyLock::new(|| {
    ItemBlueprint::new_predefined(
        MaterialType::BRONZE,
        ItemForm::BAR(
            BarByWeight::KILO
        )
    )
});

pub static BAR_KILO_TIN: LazyLock<ItemBlueprint> = LazyLock::new(|| {
    ItemBlueprint::new_predefined(
        MaterialType::TIN,
        ItemForm::BAR(
            BarByWeight::KILO
        )
    )
});