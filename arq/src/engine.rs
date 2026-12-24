pub mod game_engine;
pub mod pathfinding;
pub mod level;
pub mod command;
pub mod container_util;
pub mod combat;
pub mod engine_helpers;

pub mod message;
pub mod event;

pub enum TurnOutcome {
    Nothing,
    PlayerTurnMade,
    // Game over choices
    NewGame,
    ExitToMenu,
    Quit
}