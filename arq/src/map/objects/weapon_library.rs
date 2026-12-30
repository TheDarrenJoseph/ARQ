use std::sync::LazyLock;
use crate::map::objects::items::{ItemForm, MaterialType};
use crate::map::objects::weapon_builder::{BladedWeaponType, WeaponBlueprint};

pub static STEEL_DAGGER : LazyLock<WeaponBlueprint> = LazyLock::new(|| {
    WeaponBlueprint::new_prefedined(
        MaterialType::STEEL,
        ItemForm::BLADED(BladedWeaponType::DAGGER),
    )
});

pub static STEEL_SHORTSWORD : LazyLock<WeaponBlueprint> = LazyLock::new(|| {
    WeaponBlueprint::new_prefedined(
        MaterialType::STEEL,
        ItemForm::BLADED(BladedWeaponType::SHORT),
    )
});

pub static STEEL_LONGSWORD : LazyLock<WeaponBlueprint> = LazyLock::new(|| {
    WeaponBlueprint::new_prefedined(
        MaterialType::STEEL,
        ItemForm::BLADED(BladedWeaponType::LONG),
    )
});

pub static IRON_DAGGER : LazyLock<WeaponBlueprint> = LazyLock::new(|| {
    WeaponBlueprint::new_prefedined(
        MaterialType::IRON,
        ItemForm::BLADED(BladedWeaponType::DAGGER),
    )
});

pub static IRON_SHORTSWORD : LazyLock<WeaponBlueprint> = LazyLock::new(|| {
    WeaponBlueprint::new_prefedined(
        MaterialType::IRON,
        ItemForm::BLADED(BladedWeaponType::SHORT),
    )
});

pub static IRON_LONGSWORD : LazyLock<WeaponBlueprint> = LazyLock::new(|| {
    WeaponBlueprint::new_prefedined(
        MaterialType::IRON,
        ItemForm::BLADED(BladedWeaponType::LONG),
    )
});
