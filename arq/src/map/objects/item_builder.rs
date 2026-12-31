use std::f32::consts::PI;
use std::fmt::format;
use ratatui::widgets::Bar;
use uuid::Uuid;
use crate::character::equipment::EquipmentSlot;
use crate::error::errors::ErrorWrapper;
use crate::map::objects::builder::BlueprintBuilder;
use crate::map::objects::item_library::{BarByWeight, Coin};
use crate::map::objects::items::{Item, ItemForm, ItemType, MaterialType};
use crate::map::objects::weapon_builder::{WeaponBlueprint, WeaponBuilder};
use crate::map::tile::{Colour, Symbol};

pub struct ItemBlueprint {
    item_type: ItemType,
    item_form: ItemForm,
    material_type: MaterialType,
    name: String,
    symbol: Symbol,
    weight: f32,
    value_in_squires: u32,
    equipment_slot: Option<EquipmentSlot>,
}

impl ItemBlueprint {

    /// For library usage to allow pre-baked blueprints
    pub fn new_predefined(
        material_type: MaterialType,
        item_form: ItemForm,
    ) -> ItemBlueprint {
        let result = ItemBlueprint::new(
            material_type.clone(),
            item_form.clone(),
        );

        if result.is_ok() {
            result.unwrap()
        } else {
            panic!("Error when creating predefined weapon blueprint for {:?} and {:?}", material_type, item_form)
        }
    }

    pub fn new(
        material_type: MaterialType,
        item_form: ItemForm,
    ) -> Result<ItemBlueprint, ErrorWrapper> {
        match item_form {
            ItemForm::COIN(coin) => {
                Self::build_coin_blueprint(coin)
            },
            ItemForm::BAR(bar_by_weight) => {
                Self::build_bar_blueprint(bar_by_weight, material_type)
            },
            _ => {
                return Err(ErrorWrapper::new_internal(String::from(
                    format!(
                        "Cannot build item. Unsupported item form {:?}", item_form
                    )
                )));
            }
        }
    }

    fn determine_weight_kgs(
        material_type: MaterialType,
        item_form: ItemForm
    ) -> Result<f32, ErrorWrapper> {
        let density_grams_cm3 = material_type.density_grams_cm3() as f32;
        let weight_kg: f32 = match item_form.clone() {
            ItemForm::COIN(coin_type) => {
                coin_type.weight_kgs(&material_type)
            },
            ItemForm::BAR(bar_by_weight) => {
                bar_by_weight.weight_grams() as f32 / 1000.0
            }
            _ => {
                return Err(ErrorWrapper::new_internal(String::from(
                    format!(
                        "Cannot determine item weight. Unsupported item form {:?}", item_form
                    )
                )));
            }
        };
        Ok(weight_kg)
    }

    fn build_coin_blueprint(coin: Coin) -> Result<ItemBlueprint, ErrorWrapper> {
        let value_in_squires: u32 = coin.value_in_squires();
        match coin {
            Coin::REGENT => {
                let weight_kgs = Self::determine_weight_kgs(
                    MaterialType::GOLD,
                    ItemForm::COIN(coin.clone()),
                )?;

                Ok(
                    ItemBlueprint {
                        item_type: ItemType::COIN(coin.clone()),
                        item_form: ItemForm::COIN(coin.clone()),
                        material_type: MaterialType::GOLD,
                        name: "Gold Regent".to_string(),
                        symbol: coin.coin_symbol().into(),
                        weight: weight_kgs,
                        value_in_squires: value_in_squires,
                        equipment_slot: None,
                    }
                )
            },
            Coin::BARON => {
                let weight_kgs = Self::determine_weight_kgs(
                    MaterialType::SILVER,
                    ItemForm::COIN(coin.clone()),
                )?;
                Ok(
                    ItemBlueprint {
                        item_type: ItemType::COIN(coin.clone()),
                        item_form: ItemForm::COIN(coin.clone()),
                        material_type: MaterialType::SILVER,
                        name: "Silver Baron".to_string(),
                        symbol: coin.coin_symbol().into(),
                        weight: weight_kgs,
                        value_in_squires: value_in_squires,
                        equipment_slot: None,
                    }
                )
            },
            Coin::SQUIRE => {
                let weight_kgs = Self::determine_weight_kgs(
                    MaterialType::COPPER,
                    ItemForm::COIN(coin.clone()),
                )?;
                Ok(
                    ItemBlueprint {
                        item_type: ItemType::COIN(coin.clone()),
                        item_form: ItemForm::COIN(coin.clone()),
                        material_type: MaterialType::COPPER,
                        name: "Copper Squire".to_string(),
                        symbol: coin.coin_symbol().into(),
                        weight: weight_kgs,
                        value_in_squires: value_in_squires,
                        equipment_slot: None,
                    }
                )
            }
        }
    }

    fn build_bar_blueprint(bar_by_weight: BarByWeight, material_type: MaterialType) -> Result<ItemBlueprint, ErrorWrapper> {
        let value_in_squires: u32 = bar_by_weight.value_in_squires(&material_type);
        let weight_kgs = Self::determine_weight_kgs(
            material_type.clone(),
            ItemForm::BAR(bar_by_weight.clone())
        )?;

        let item_name = format!("{} {} Bar", bar_by_weight.name(), material_type.name());
        Ok(
            ItemBlueprint {
                item_type: ItemType::ITEM,
                item_form: ItemForm::BAR(bar_by_weight.clone()),
                material_type,
                name: item_name,
                symbol: bar_by_weight.symbol().into(),
                weight: weight_kgs,
                value_in_squires: value_in_squires,
                equipment_slot: None,
            }
        )
    }
}

/// Builds individual Item instances based on a blueprint
/// TODO currently this is a direct blueprint -> Item build but eventually we will introduce stuff like Quality etc,
/// which is where these builders will expand
pub struct ItemBuilder<'a> {
    blueprint: &'a ItemBlueprint,
}

impl<'a> BlueprintBuilder<'a, ItemBlueprint, Item> for ItemBuilder<'a> {
    fn new(blueprint: &'a ItemBlueprint) -> ItemBuilder<'a> {
        ItemBuilder { blueprint }
    }

    fn build(&self) -> Item {
        let blueprint = &self.blueprint;
        Item {
            id: Uuid::new_v4(),
            item_type: blueprint.item_type.clone(),
            item_form: blueprint.item_form.clone(),
            material_type: blueprint.material_type.clone(),
            name: blueprint.name.clone(),
            symbol: blueprint.symbol.clone(),
            weight_in_kgs: blueprint.weight.clone(),
            value_in_squires: blueprint.value_in_squires.clone(),
            equipment_slot: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::map::tile::Colour;
use crate::map::tile::Symbol;
use crate::map::objects::builder::BlueprintBuilder;
    use std::sync::LazyLock;
    use crate::map::objects::item_builder::ItemBuilder;
    use crate::map::objects::item_library::{Coin, COIN_GOLD_REGENT, COIN_SILVER_BARON, COIN_COPPER_SQUIRE};
    use crate::map::objects::items::{ItemForm, ItemType, MaterialType};

    #[test]
    pub fn test_build_library_coin_gold_regent() {
        // GIVEN a builder with the relevant blueprint for the coin
        let blueprint = LazyLock::force(&COIN_GOLD_REGENT);
        let builder = ItemBuilder::new(blueprint);

        // WHEN we call build
        let item = builder.build();

        // THEN we expect everything to match out expectations
        assert_eq!(
            ItemType::COIN(Coin::REGENT),
            item.get_type().clone()
        );
        assert_eq!(
            ItemForm::COIN(Coin::REGENT),
            item.get_form().clone()
        );
        assert_eq!(
            MaterialType::GOLD,
            item.material_type
        );
        assert_eq!("Gold Regent", item.get_name());
        assert_eq!(
            Symbol {
                character: 'R',
                colour: Colour::White,
             },
            item.symbol
        );
        assert_eq!(10.978232, item.get_weight_grams());
        assert_eq!(240, item.value_in_squires);
        assert_eq!(None, item.equipment_slot);
    }

    #[test]
    pub fn test_build_library_coin_silver_baron() {
        // GIVEN a builder with the relevant blueprint for the coin
        let blueprint = LazyLock::force(&COIN_SILVER_BARON);
        let builder = ItemBuilder::new(blueprint);

        // WHEN we call build
        let item = builder.build();

        // THEN we expect everything to match out expectations
        assert_eq!(
            ItemType::COIN(Coin::BARON),
            item.get_type().clone()
        );
        assert_eq!(
            ItemForm::COIN(Coin::BARON),
            item.get_form().clone()
        );
        assert_eq!(
            MaterialType::SILVER,
            item.material_type
        );
        assert_eq!("Silver Baron", item.get_name());
        assert_eq!(
            Symbol {
                character: 'b',
                colour: Colour::White,
            },
            item.symbol
        );
        assert_eq!(5.424198, item.get_weight_grams());
        assert_eq!(12, item.value_in_squires);
        assert_eq!(None, item.equipment_slot);
    }

    #[test]
    pub fn test_build_library_coin_copper_squires() {
        // GIVEN a builder with the relevant blueprint for the coin
        let blueprint = LazyLock::force(&COIN_COPPER_SQUIRE);
        let builder = ItemBuilder::new(blueprint);

        // WHEN we call build
        let item = builder.build();

        // THEN we expect everything to match out expectations
        assert_eq!(
            ItemType::COIN(Coin::SQUIRE),
            item.get_type().clone()
        );
        assert_eq!(
            ItemForm::COIN(Coin::SQUIRE),
            item.get_form().clone()
        );
        assert_eq!(
            MaterialType::COPPER,
            item.material_type
        );
        assert_eq!("Copper Squire", item.get_name());
        assert_eq!(
            Symbol {
                character: 's',
                colour: Colour::White,
            },
            item.symbol
        );
        assert_eq!(9.64593, item.get_weight_grams());
        assert_eq!(1, item.value_in_squires);
        assert_eq!(None, item.equipment_slot);
    }
}