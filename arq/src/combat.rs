use crate::character::characters::Characters;

#[derive(Clone, Debug)]
pub struct CombatData {
    characters: Characters,
    combat_state: CombatState
}

impl CombatData {
    pub const fn new(characters: Characters) -> Self {
        CombatData {
            characters,
            combat_state: CombatState::Initial
        }
    }

    pub fn get_characters(&self) -> &Characters {
        &self.characters
    }

    pub fn get_combat_state(&self) -> &CombatState {
        &self.combat_state
    }
}

#[derive(Clone, Debug)]
pub enum CombatState {
    Initial,
    InProgress,
    Victory,
    Loss,
    Fled
}