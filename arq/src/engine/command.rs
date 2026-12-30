use crate::engine::command::character_info::CharacterInfoCommand;
use crate::engine::command::combat_command::CombatCommand;
use crate::engine::command::dialog_command::DialogCommand;
use crate::engine::command::game_over_command::GameOverChoicesCommand;
use crate::engine::command::generate_map::GenerateMapCommand;
use crate::engine::command::look_command::LookCommand;
use crate::engine::command::menu_command::MenuCommand;
use crate::engine::command::open_command::OpenCommand;
use crate::engine::level::Levels;
use crate::map::position::Side;
use crate::settings::Settings;
use crate::ui::ui_wrapper::UIWrapper;

pub(crate) mod character_info;
pub(crate) mod command;
pub(crate) mod dialog_command;
pub(crate) mod game_over_command;
pub(crate) mod generate_map;
pub(crate) mod look_command;
pub(crate) mod menu_command;
pub(crate) mod open_command;
pub(crate) mod combat_command;
pub(crate) mod util;

pub enum CommandContext {
    MapView(Option<Side>),
    CharacterInfo(CharacterInfoCommand),
    GenerateMap(GenerateMapCommand),
    Combat(CombatCommand),
    Open(OpenCommand),
    Look(LookCommand),
    Menu(MenuCommand),
    GameOver(GameOverChoicesCommand),
    Dialog(DialogCommand),
}

pub struct CommandState<'a, B: 'static + ratatui::backend::Backend> {
    pub levels: &'a mut Levels,
    pub ui_wrapper: &'a mut UIWrapper<B>,
    pub settings: Settings,
}
