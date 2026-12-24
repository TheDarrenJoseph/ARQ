use crate::map::position::Side;
use crate::map::position::Side::{BOTTOM, LEFT, RIGHT, TOP};
use crate::ui::bindings::action_bindings::PlayerAction::{DevBeginCombat, Escape, LookAround, MovePlayer, OpenNearby, ShowCharacterInfo};
use crate::ui::bindings::input_bindings::KeyBindings;
use std::collections::HashMap;
use crossterm::event::KeyCode;

#[derive(Debug, Clone)]
pub enum PlayerAction {
    ShowCharacterInfo, // Displays inventory and other character info
    DevBeginCombat, // For development of combat view
    LookAround,
    OpenNearby,
    MovePlayer(Side),
    Escape // This can open the pause menu, close a container view, etc
}

#[derive(Debug, Clone)]
pub struct ActionKeyBindings {
   pub bindings : HashMap<KeyCode, PlayerAction>
}

pub fn build_default_action_keybindings() -> ActionKeyBindings {
    let mut bindings = HashMap::new();
    bindings.insert(KeyCode::Esc, Escape);
    bindings.insert(KeyCode::Char('c'), DevBeginCombat);
    bindings.insert(KeyCode::Char('i'), ShowCharacterInfo);
    bindings.insert(KeyCode::Char('k'), LookAround);
    bindings.insert(KeyCode::Char('o'), OpenNearby);
    
    
    // Player movement bindings (arrows)
    bindings.insert(KeyCode::Up, MovePlayer(TOP));
    bindings.insert(KeyCode::Down, MovePlayer(BOTTOM));
    bindings.insert(KeyCode::Left, MovePlayer(LEFT));
    bindings.insert(KeyCode::Right, MovePlayer(RIGHT));
    
    // Player movement bindings (WASD)
    bindings.insert(KeyCode::Char('w'), MovePlayer(TOP));
    bindings.insert(KeyCode::Char('s'), MovePlayer(BOTTOM));
    bindings.insert(KeyCode::Char('a'), MovePlayer(LEFT));
    bindings.insert(KeyCode::Char('d'), MovePlayer(RIGHT));

    ActionKeyBindings {
        bindings
    }
}

impl KeyBindings<PlayerAction> for ActionKeyBindings {
    fn get_bindings(&self) -> &HashMap<KeyCode, PlayerAction> {
       &self.bindings
    }

    fn get_input(&self, key: KeyCode) -> Option<&PlayerAction> {
        self.get_bindings().get(&key)
    }
}


