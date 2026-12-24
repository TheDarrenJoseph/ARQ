use crate::ui::bindings::input_bindings::KeyBindings;
use std::collections::HashMap;
use crossterm::event::KeyCode;

#[derive(Debug, Clone)]
pub enum InventoryInput {
}

#[derive(Debug, Clone)]
pub struct InventoryKeyBindings {
    pub bindings : HashMap<KeyCode, InventoryInput>
}

impl KeyBindings<InventoryInput> for InventoryKeyBindings {
    fn get_bindings(&self) -> &HashMap<KeyCode, InventoryInput> {
        &self.bindings
    }

    fn get_input(&self, key: KeyCode) -> Option<&InventoryInput> {
        self.get_bindings().get(&key)
    }
}
