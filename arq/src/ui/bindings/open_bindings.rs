use crate::ui::bindings::open_bindings::OpenInput::OpenCenter;
use crate::map::position::Side;
use crate::ui::bindings::input_bindings::KeyBindings;
use crate::ui::bindings::open_bindings::OpenInput::{OpenDown, OpenLeft, OpenRight, OpenUp};
use std::collections::HashMap;
use crossterm::event::KeyCode;

#[derive(Debug, Clone)]
pub enum OpenInput {
    OpenCenter,
    OpenUp,
    OpenDown,
    OpenLeft,
    OpenRight
}

#[derive(Debug, Clone)]
pub struct OpenKeyBindings {
    bindings : HashMap<KeyCode, OpenInput>
}

pub fn build_default_open_keybindings() -> OpenKeyBindings {
    let mut bindings = HashMap::new();
    bindings.insert(KeyCode::Char('o'), OpenCenter);

    bindings.insert(KeyCode::Up, OpenUp);
    bindings.insert(KeyCode::Char('w'), OpenUp);

    bindings.insert(KeyCode::Down, OpenDown);
    bindings.insert(KeyCode::Char('a'), OpenDown);

    bindings.insert(KeyCode::Left, OpenLeft);
    bindings.insert(KeyCode::Char('s'), OpenLeft);

    bindings.insert(KeyCode::Right, OpenRight);
    bindings.insert(KeyCode::Char('d'), OpenRight);

    OpenKeyBindings {
        bindings
    }
}

impl KeyBindings<OpenInput> for OpenKeyBindings {
    fn get_bindings(&self) -> &HashMap<KeyCode, OpenInput> {
       &self.bindings
    }

    fn get_input(&self, key: KeyCode) -> Option<&OpenInput> {
        self.get_bindings().get(&key)
    }
}

pub fn map_open_input_to_side(look_input: OpenInput) -> Option<Side> {
    match look_input {
        OpenInput::OpenUp => Option::from(Side::TOP),
        OpenInput::OpenDown => Option::from(Side::BOTTOM),
        OpenInput::OpenLeft => Option::from(Side::LEFT),
        OpenInput::OpenRight => Option::from(Side::RIGHT),
        _ =>  None
    }
}


