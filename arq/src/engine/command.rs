use crate::settings::Settings;
use crate::map::position::Side;
use ratatui::backend::Backend;
use crate::engine::command::character_info::CharacterInfoCommand;
use crate::engine::command::dialog_command::DialogCommand;
use crate::engine::command::game_over_command::GameOverChoicesCommand;
use crate::ui::ui_wrapper::UIWrapper;
use crate::engine::level::Levels;
use crate::engine::command::generate_map::GenerateMapCommand;
use crate::engine::command::look_command::LookCommand;
use crate::engine::command::menu_command::MenuCommand;
use crate::engine::command::open_command::OpenCommand;
use crate::engine::event::ui::TerminalEventHandler;
use crate::terminal::terminal_manager::TerminalManager;
use crate::ui::ui::UI;

pub(crate) mod command;
pub(crate) mod generate_map;
pub(crate) mod open_command;
pub(crate) mod look_command;
pub(crate) mod character_info;
pub(crate) mod util;
pub(crate) mod menu_command;
pub(crate) mod game_over_command;
pub(crate) mod dialog_command;
mod combat_command;

pub enum CommandContext {
    MapView(Option<Side>),
    CharacterInfo(CharacterInfoCommand),
    GenerateMap(GenerateMapCommand),
    Combat,
    Open(OpenCommand),
    Look(LookCommand),
    Menu(MenuCommand),
    GameOver(GameOverChoicesCommand),
    Dialog(DialogCommand)
}

pub struct CommandState<'a, B: 'static + ratatui::backend::Backend> {
    pub levels: &'a mut Levels,
    pub ui_wrapper: &'a mut UIWrapper<B>,
    pub settings: Settings
}