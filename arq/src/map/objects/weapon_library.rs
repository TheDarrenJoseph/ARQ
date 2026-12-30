use std::sync::LazyLock;
use crate::map::objects::items::{Dimensions, ItemForm, MaterialType};
use crate::map::objects::weapon_builder::{WeaponBlueprint};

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
            BladedWeaponType::SHORT => String::from("Shortsword"),
            BladedWeaponType::LONG => String::from("Longsword"),
        };
    }

    pub fn dimensions_cm(&self) -> Dimensions {
        return match self {
            BladedWeaponType::DAGGER => {
                Dimensions {
                    height_cm: 0.4, // ~4mm blade thickness
                    width_cm: 2.4,  // ~24mm blade width
                    length_cm: 43.0,
                }
            }
            BladedWeaponType::SHORT => {
                Dimensions {
                    height_cm: 0.4,  // ~4mm blade thickness
                    width_cm: 4.5,   // ~45mm blade width
                    length_cm: 97.0, // ~97cm total length
                }
            }
            BladedWeaponType::LONG => {
                Dimensions {
                    height_cm: 0.4,   // ~4mm blade thickness
                    width_cm: 4.5,    // ~45mm blade width
                    length_cm: 110.0, // 110cm total length
                }
            }
        };
    }
}

pub static STEEL_DAGGER : LazyLock<WeaponBlueprint> = LazyLock::new(|| {
    WeaponBlueprint::new_predefined(
        MaterialType::STEEL,
        ItemForm::BLADED(BladedWeaponType::DAGGER),
    )
});

pub static STEEL_SHORTSWORD : LazyLock<WeaponBlueprint> = LazyLock::new(|| {
    WeaponBlueprint::new_predefined(
        MaterialType::STEEL,
        ItemForm::BLADED(BladedWeaponType::SHORT),
    )
});

pub static STEEL_LONGSWORD : LazyLock<WeaponBlueprint> = LazyLock::new(|| {
    WeaponBlueprint::new_predefined(
        MaterialType::STEEL,
        ItemForm::BLADED(BladedWeaponType::LONG),
    )
});

pub static IRON_DAGGER : LazyLock<WeaponBlueprint> = LazyLock::new(|| {
    WeaponBlueprint::new_predefined(
        MaterialType::IRON,
        ItemForm::BLADED(BladedWeaponType::DAGGER),
    )
});

pub static IRON_SHORTSWORD : LazyLock<WeaponBlueprint> = LazyLock::new(|| {
    WeaponBlueprint::new_predefined(
        MaterialType::IRON,
        ItemForm::BLADED(BladedWeaponType::SHORT),
    )
});

pub static IRON_LONGSWORD : LazyLock<WeaponBlueprint> = LazyLock::new(|| {
    WeaponBlueprint::new_predefined(
        MaterialType::IRON,
        ItemForm::BLADED(BladedWeaponType::LONG),
    )
});
