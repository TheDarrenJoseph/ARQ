use crate::error::errors::ErrorWrapper;
use crate::ui::bindings::action_bindings::PlayerAction;

/*
 A command is a way for an action to be executed upon the game state

 This can range from simple operations ran on their own to "view" style commands
 that take control of I/O and UI rendering for their lifespan
 */
pub trait Command<T> {
    async fn execute(&mut self) -> Result<T, ErrorWrapper>;
}

/*
Some commands take Actions on behalf of the Player, and handle input as part of these
Such as looking around, moving, and opening things
 */
pub trait CommandPlayerAction<Input> {
    fn can_handle_action(&self, action: PlayerAction) -> bool;

    async fn handle_input(&mut self, input: Option<&Input>) -> Result<(), ErrorWrapper>;
}