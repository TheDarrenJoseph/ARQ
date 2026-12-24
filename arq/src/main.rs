extern crate core;

use crate::engine::TurnOutcome;
use std::io;
use log::info;
use ratatui::backend::CrosstermBackend;
use termion::input::TermRead;
use termion::raw::RawTerminal;
use crate::engine::engine_helpers::menu::menu_command;
use crate::engine::game_engine::{build_game_engine, GameEngine};
use crate::error::errors::ErrorWrapper;
use crate::ui::ui::MenuChoice;
use crate::ui::ui::MenuChoice::PlayOrResume;

mod global_flags;
mod error;
mod engine;
mod character;
mod terminal;
mod ui;
mod menu;
mod settings;
mod view;
mod widget;
mod test;
mod item_list_selection;
mod option_list_selection;
mod util;
mod progress;
mod sound;
pub mod map;

async fn begin() -> Result<(), ErrorWrapper> {
    let game_engine: Result<GameEngine<CrosstermBackend<RawTerminal<std::io::Stdout>>>, ErrorWrapper>;
    let terminal_manager = terminal::terminal_manager::init().unwrap();
    game_engine = build_game_engine(terminal_manager);
    let mut engine = game_engine.unwrap();

    // Start the thread for input handling / event messaging
    engine.ui_wrapper.terminal_event_handler.spawn_thread();

    log::info!("Displaying start menu..");
    let mut exit_game = false;
    while !exit_game {
        engine.init()?;

        if let Some(smc) = menu_command(&mut engine).await? {
            match smc {
                MenuChoice::PlayOrResume => {
                    loop {
                        engine.ui_wrapper.ui.render_additional = true;
                        if !engine.is_game_running() {
                            info!("Starting game..");
                            let result = engine.start_game().await;
                            match result {
                                Ok(goc) => {
                                    match goc {
                                        TurnOutcome::Nothing => {}
                                        TurnOutcome::PlayerTurnMade => {},
                                        TurnOutcome::NewGame => {
                                            engine.rebuild();
                                        }
                                        TurnOutcome::ExitToMenu => {
                                            engine.rebuild();
                                            break;
                                        }
                                        TurnOutcome::Quit => {
                                            exit_game = true;
                                            break;
                                        }
                                    }
                                },
                                Err(e) => {
                                    println!("Fatal error: {}", e);
                                    engine.ui_wrapper.terminal_event_handler.next_key().await.expect("Should return Key input");
                                    break;
                                }
                            }
                        }
                    }
                },
                MenuChoice::Quit => {
                    exit_game = true;
                },
                _ => {
                    // anything else handled by the menu command
                }
            }
        }
    }

    // Just in case we didn't shutdown properly and end up here..
    engine.ui_wrapper.terminal_event_handler.shutdown().await;

    engine.ui_wrapper.terminal_manager.clear_screen().expect("Failed to clear screen");
    ratatui::restore();
    Ok(())
}

#[tokio::main(worker_threads = 3)]
async fn main<>() {
    log4rs::init_file("log4rs.yaml", Default::default()).unwrap();
    begin().await.expect("Failure in main thread!");
}
