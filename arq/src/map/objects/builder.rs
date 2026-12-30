use uuid::Uuid;
use crate::map::objects::items::Item;
use crate::map::objects::weapon_builder::{WeaponBlueprint, WeaponBuilder};

pub trait BlueprintBuilder<'a, B, T>  {
   fn new(blueprint: &'a B) -> Self where Self: Sized;
   fn build(&self) -> T;
}