use crate::map::position::Side;
use crate::ui::bindings::action_bindings::ActionKeyBindings;
use crate::ui::bindings::inventory_bindings::InventoryKeyBindings;
use crate::ui::bindings::look_bindings::LookKeyBindings;
use crate::ui::bindings::open_bindings::OpenKeyBindings;
use std::collections::HashMap;
use crossterm::event::KeyCode;

pub(crate) fn key_to_side(key : KeyCode) -> Option<Side> {
    return match key {
        KeyCode::Up | KeyCode::Char('w')=> {
            Some(Side::TOP)
        },
        KeyCode::Down | KeyCode::Char('s') => {
            Some(Side::BOTTOM)
        },
        KeyCode::Left | KeyCode::Char('a') => {
            Some(Side::LEFT)
        },
        KeyCode::Right | KeyCode::Char('d') => {
            Some(Side::RIGHT)
        },
        _ => {
            None
        }
    }
}

pub trait KeyBindings<T> {
    fn get_bindings(&self) -> &HashMap<KeyCode, T>;
    fn get_input(&self, key: KeyCode) -> Option<&T>;
}


#[derive(Debug, Clone)]
pub struct CommandSpecificKeyBindings {
    pub inventory_key_bindings: InventoryKeyBindings,
    pub look_key_bindings: LookKeyBindings,
    pub open_key_bindings: OpenKeyBindings
}

#[derive(Debug, Clone)]
pub struct AllKeyBindings {
    pub action_key_bindings: ActionKeyBindings,
    pub command_specific_key_bindings: CommandSpecificKeyBindings,
}