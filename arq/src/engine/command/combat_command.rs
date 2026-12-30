use crate::combat::CombatData;
use crate::engine::command::CommandState;
use crate::engine::command::command::Command;
use crate::engine::command::command::CommandResult;
use crate::error::errors::ErrorWrapper;

pub struct CombatCommand {
    pub combat: CombatData,
}

impl<B: ratatui::backend::Backend + 'static> Command<(), B> for CombatCommand {
    async fn execute(
        &mut self,
        _state: CommandState<'_, B>,
    ) -> Result<CommandResult<()>, ErrorWrapper> {
        // TODO
        return Ok(CommandResult::for_continue(()));
    }
}
