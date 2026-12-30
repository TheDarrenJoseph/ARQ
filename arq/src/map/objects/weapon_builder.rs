use std::sync::LazyLock;
use uuid::Uuid;

use crate::character::equipment::EquipmentSlot;
use crate::error::errors::ErrorWrapper;
use crate::map::objects::items::{Dimensions, Item, ItemForm, ItemType, MaterialType, Weapon};
use crate::map::tile::{Colour, Symbol};

pub struct WeaponBlueprint {
    weapon: Weapon,
    item_type: ItemType,
    item_form: ItemForm,
    material_type: MaterialType,
    name: String,
    symbol: Symbol, // TODO allow using the colour for 'special' weapons?
    weight: f32,
    value: i32,
    equipment_slot: Option<EquipmentSlot>,
}

impl WeaponBlueprint {
    pub fn new_prefedined(
        material_type: MaterialType,
        item_form: ItemForm,
    ) -> WeaponBlueprint {
        let result = WeaponBlueprint::new(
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
    ) -> Result<WeaponBlueprint, ErrorWrapper> {
        let material_strength = Self::material_damage(material_type.clone())?;
        let density_grams_cm3 = material_type.density_grams_cm3() as f32;

        let weight_kg: f32 = match item_form.clone() {
            ItemForm::BLADED(sword_type) => {
                let dimensions_cm = sword_type.dimensions_cm();
                let area_cm3 = dimensions_cm.area();
                (density_grams_cm3 * area_cm3) / 1000.0
            }
            _ => {
                // Default to 1KG
                1.0
            }
        };

        let name = match item_form.clone() {
            ItemForm::BLADED(sword_type) => {
                format!("{} {}", &material_type.name(), sword_type.name())
            }
            _ => {
                "".to_string() // Default to empty name
            }
        };

        Ok(WeaponBlueprint {
            weapon: Weapon {
                damage: material_strength,
            },
            item_type: ItemType::ITEM,
            item_form,
            material_type,
            name,
            symbol: Symbol {
                character: '|',
                colour: Colour::White,
            },
            weight: weight_kg,
            value: 1,
            equipment_slot: None,
        })
    }

    /* Abstract damage amount */
    fn material_damage(material_type: MaterialType) -> Result<i32, ErrorWrapper> {
        return match material_type {
            MaterialType::IRON => Ok(20),
            MaterialType::STEEL => Ok(30),
            MaterialType::SILVER => Ok(18),
            MaterialType::GOLD => Ok(10),
            // Future TODO potentially allow UNKNOWN types, but we'd need to provide data for it's properties as a weapon
            _ => Err(ErrorWrapper::new_internal(format!(
                "Unsupported material type for a weapon: {:?}",
                material_type
            ))),
        };
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BladedWeaponType {
    DAGGER,
    SHORT,
    LONG,
}

impl BladedWeaponType {
    pub fn name(&self) -> String {
        return match self {
            BladedWeaponType::DAGGER => String::from("Dagger"),
            BladedWeaponType::SHORT => String::from("Short Sword"),
            BladedWeaponType::LONG => String::from("Longsword"),
        };
    }

    pub fn dimensions_cm(&self) -> Dimensions {
        return match self {
            BladedWeaponType::DAGGER => {
                Dimensions {
                    height: 0.4, // ~4mm blade thickness
                    width: 2.4,  // ~24mm blade width
                    length: 43.0,
                }
            }
            BladedWeaponType::SHORT => {
                Dimensions {
                    height: 0.4,  // ~4mm blade thickness
                    width: 4.5,   // ~45mm blade width
                    length: 97.0, // ~97cm total length
                }
            }
            BladedWeaponType::LONG => {
                Dimensions {
                    height: 0.4,   // ~4mm blade thickness
                    width: 4.5,    // ~45mm blade width
                    length: 110.0, // 110cm total length
                }
            }
        };
    }
}

pub struct WeaponBuilder<'a> {
    blueprint: &'a WeaponBlueprint,
}

impl<'a> WeaponBuilder<'a> {
    pub fn new(blueprint: &'a WeaponBlueprint) -> WeaponBuilder<'a> {
        WeaponBuilder { blueprint }
    }

    pub fn build(&self) -> Item {
        let blueprint = &self.blueprint;
        Item {
            id: Uuid::new_v4(),
            item_type: blueprint.item_type.clone(),
            item_form: blueprint.item_form.clone(),
            material_type: blueprint.material_type.clone(),
            name: blueprint.name.clone(),
            symbol: blueprint.symbol.clone(),
            weight: blueprint.weight.clone(),
            value: blueprint.value.clone(),
            equipment_slot: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::LazyLock;
    use crate::map::objects::items::{ItemForm, ItemType, MaterialType, Weapon};
    use crate::map::objects::weapon_builder::{BladedWeaponType, WeaponBlueprint, WeaponBuilder};
    use crate::map::objects::weapon_library::STEEL_SHORTSWORD;

    #[test]
    pub fn test_build_library_steel_dagger() {
        // GIVEN a builder with the relevant blueprint for a Steel Dagger
        let blueprint = WeaponBlueprint::new(
            MaterialType::STEEL,
            ItemForm::BLADED(BladedWeaponType::DAGGER),
        )
        .unwrap();
        let builder = WeaponBuilder::new(&blueprint);

        // WHEN we call build
        let weapon = builder.build();

        // THEN we expect everything to match out expectations
        assert_eq!(
            ItemType::WEAPON(Weapon { damage: 30 }),
            weapon.get_type().clone()
        );
        assert_eq!("Steel Dagger", weapon.get_name());
        // Weight in Kilograms
        assert_eq!(0.33024, weapon.weight);
    }

    #[test]
    pub fn test_build_library_steel_short_sword() {
        // GIVEN a builder with the relevant blueprint for a Steel Shortsword
        let blueprint = LazyLock::force(&STEEL_SHORTSWORD);
        let builder = WeaponBuilder::new(blueprint);

        // WHEN we call build
        let weapon = builder.build();

        // THEN we expect everything to match out expectations
        assert_eq!(
            ItemType::WEAPON(Weapon { damage: 30 }),
            weapon.get_type().clone()
        );
        assert_eq!("Steel Arming Sword", weapon.get_name());
        // Weight in Kilograms
        assert_eq!(1.3968, weapon.weight);
    }

    #[test]
    pub fn test_build_libary_steel_long_sword() {
        // GIVEN a builder with the relevant blueprint for a Steel Long Sword
        let blueprint = LazyLock::force(&STEEL_SHORTSWORD);
        let builder = WeaponBuilder::new(blueprint);

        // WHEN we call build
        let weapon = builder.build();

        // THEN we expect everything to match out expectations
        assert_eq!(
            ItemType::WEAPON(Weapon { damage: 30 }),
            weapon.get_type().clone()
        );
        assert_eq!("Steel Longsword", weapon.get_name());
        // Weight in Kilograms
        assert_eq!(1.5840001, weapon.weight);
    }
}
