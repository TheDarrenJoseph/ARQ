use crate::engine::command::command::CommandResult;
use crate::character::battle::Battle;
use crate::engine::command::command::Command;
use crate::engine::command::command::CommandIntent::Continue;
use crate::engine::command::CommandState;
use crate::engine::command::util::CurrentContainersData;
use crate::engine::event::ui::TerminalEventHandler;
use crate::engine::level::Level;
use crate::error::errors::ErrorWrapper;
use crate::terminal::terminal_manager::TerminalManager;
use crate::ui::bindings::open_bindings::OpenKeyBindings;
use crate::ui::ui::UI;

pub struct CombatCommand {
    pub battle: Battle
}

impl<B: ratatui::backend::Backend + 'static> Command<(), B> for CombatCommand {
    async fn execute(&mut self, state: CommandState<'_, B>) -> Result<CommandResult<()>, ErrorWrapper> {
        // TODO
        return Ok(
            CommandResult::for_continue(())
        )
    }
}