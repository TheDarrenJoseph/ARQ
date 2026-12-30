use crate::character::characters::Characters;
use crate::error::errors::ErrorWrapper;

#[derive(Clone, Debug)]
pub struct CombatData {
    characters: Characters,
    turn: u16,
    combat_state: CombatState
}

impl CombatData {
    pub const fn new(characters: Characters) -> Self {
        CombatData {
            characters,
            turn: 0,
            combat_state: CombatState::Initial
        }
    }

    pub fn make_turn(&mut self) -> Result<CombatTurnResult, ErrorWrapper> {
        if let Some(player) = self.characters.get_player() {
            self.turn += 1;
            let actions : Vec<CombatAction> = Vec::new();

            // TODO add actions / turn stuff

            return Ok(
                CombatTurnResult {
                    actions
                }
            )
        } else {
            return Err(ErrorWrapper::new_internal(String::from(
                "Cannot make battle turn (the player is missing!)",
            )));
        }
    }

    pub fn get_characters(&self) -> &Characters {
        &self.characters
    }

    pub fn get_combat_state(&self) -> &CombatState {
        &self.combat_state
    }
}

pub struct CombatAction {
    action_type: CombatActionType,
}

pub enum CombatActionType {
    Skip,
    Attack,
    // TODO other combat actions such as potions, changing equipment
    Flee
}

pub struct CombatTurnResult {
    actions: Vec<CombatAction>,
}

#[derive(Clone, Debug)]
pub enum CombatState {
    Initial,
    InProgress,
    Victory,
    Loss,
    Fled
}