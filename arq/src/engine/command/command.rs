use crate::engine::command::CommandState;
use crate::engine::command::command::CommandIntent::{Continue, Done};
use crate::error::errors::ErrorWrapper;
use crate::ui::bindings::action_bindings::PlayerAction;
use ratatui::backend::Backend;

/*
A command is a way for an action to be executed upon the game state

This can range from simple operations ran on their own to "view" style commands
that take control of I/O and UI rendering for their lifespan
*/
pub trait Command<T, B: 'static + Backend> {
    async fn execute(
        &mut self,
        state: CommandState<'_, B>,
    ) -> Result<CommandResult<T>, ErrorWrapper>;
}

pub enum CommandIntent {
    Continue,
    Done,
}

pub struct CommandResult<T> {
    pub result: T,
    pub command_intent: CommandIntent,
}

impl<T> CommandResult<T> {
    pub fn for_continue(result: T) -> Self {
        CommandResult {
            result: result,
            command_intent: Continue,
        }
    }

    pub fn for_done(result: T) -> Self {
        CommandResult {
            result: result,
            command_intent: Done,
        }
    }
}
