use crate::character::equipment::WeaponSlot;

#[derive(Debug, Clone)]
pub enum CombatTurnChoiceEventType {
    ATTACK(WeaponSlot),
    FLEE,
}
