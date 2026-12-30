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
}

pub static COIN_GOLD_REGENT: LazyLock<ItemBlueprint> = LazyLock::new(|| {
   ItemBlueprint::new_predefined(
       MaterialType::GOLD,
       ItemForm::COIN(
           Coin::REGENT
       )
   ) 
});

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