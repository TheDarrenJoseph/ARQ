use crate::TurnOutcome;
use crate::engine::game_engine::GameEngine;
use crate::error::errors::{ErrorType, ErrorWrapper};
use log::error;
use crate::engine::command::command::CommandResult;

pub async fn game_loop<B: ratatui::backend::Backend + Send>(engine: &mut GameEngine<B>) -> Result<CommandResult<TurnOutcome>, ErrorWrapper> {
    engine.ui_wrapper.ui.show_console();

    while engine.is_game_running() {
        engine.add_or_update_additional_widgets();

        engine.re_render_all().await?;

        let turn_outcome = engine.player_turn().await;
        match turn_outcome {
            Ok(outcome) => {
                match outcome.result {
                    TurnOutcome::Nothing => {
                        return Ok(CommandResult::for_continue(TurnOutcome::Nothing));
                    }
                    // Everything that needs to happen after every player turn
                    TurnOutcome::PlayerTurnMade => {
                        npc_turns(engine)?;
                        return Ok(CommandResult::for_continue(TurnOutcome::PlayerTurnMade));
                    },
                    TurnOutcome::NewGame | TurnOutcome::ExitToMenu | TurnOutcome::Quit => {
                        return Ok(outcome);
                    }
                }
            }
            Err(e) => {
                match e.error_type {
                    // Handle displayable errors by putting the message into the console
                    ErrorType::DISPLAYABLE => {
                        engine.ui_wrapper.ui.set_console_buffer(e.displayable_message.clone().unwrap());
                        engine.ui_wrapper.re_render()?;
                    }
                    // Handle internal errors by logging them
                    ErrorType::INTERNAL => {
                        error!("Internal error: {}", e);
                    }
                    ErrorType::IO => {
                        return Err(e)
                    }
                }
            }
        }
    }
    Ok(CommandResult::for_done(TurnOutcome::Nothing))
}

fn npc_turns<B: ratatui::backend::Backend + Send>(_engine: &mut GameEngine<B>)  -> Result<(), ErrorWrapper> {
    // TODO NPC movement
    return Ok(());
}
