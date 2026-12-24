use crate::map::position::Side;
use crate::ui::bindings::input_bindings::KeyBindings;
use std::collections::HashMap;
use crossterm::event::KeyCode;

#[derive(Debug, Clone)]
pub enum LookInput {
    LookUp,
    LookDown,
    LookLeft,
    LookRight,
    LookCurrent
}

#[derive(Debug, Clone)]
pub struct LookKeyBindings {
    bindings: HashMap<KeyCode, LookInput>
}

pub fn build_default_look_keybindings() -> LookKeyBindings {
    let mut bindings = HashMap::new();
    bindings.insert(KeyCode::Up, LookInput::LookUp);
    bindings.insert(KeyCode::Char('w'), LookInput::LookUp);
    
    bindings.insert(KeyCode::Down, LookInput::LookDown);
    bindings.insert(KeyCode::Char('a'), LookInput::LookDown);
    
    bindings.insert(KeyCode::Left, LookInput::LookLeft);
    bindings.insert(KeyCode::Char('s'), LookInput::LookLeft);
    
    bindings.insert(KeyCode::Right, LookInput::LookRight);
    bindings.insert(KeyCode::Char('d'), LookInput::LookRight);

    LookKeyBindings { 
        bindings
    }
}

impl KeyBindings<LookInput> for LookKeyBindings {
    fn get_bindings(&self) -> &HashMap<KeyCode, LookInput> {
        &self.bindings
    }

    fn get_input(&self, key: KeyCode) -> Option<&LookInput> {
        self.get_bindings().get(&key)
    }
}

pub fn map_look_input_to_side(look_input: Option<&LookInput>) -> Option<Side> {
    return if let Some(input) = look_input {
        match input {
            LookInput::LookUp => Option::from(Side::TOP),
            LookInput::LookDown => Option::from(Side::BOTTOM),
            LookInput::LookLeft => Option::from(Side::LEFT),
            LookInput::LookRight => Option::from(Side::RIGHT),
            _ =>  None
        }
    } else {
        None
    }
}
