pub mod combat;
pub mod command;
pub mod container_util;
pub mod engine_helpers;
pub mod event;
pub mod game_engine;
pub mod level;
pub mod pathfinding;

pub enum TurnOutcome {
    Nothing,
    PlayerTurnMade,
    // Game over choices
    NewGame,
    ExitToMenu,
    Quit,
}
