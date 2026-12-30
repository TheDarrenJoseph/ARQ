use std::io::Error;

use crate::engine::command::CommandState;
use crate::engine::command::command::{Command, CommandResult};
use crate::engine::command::menu_command::{MenuCommand, MenuResult};
use crate::engine::game_engine::GameEngine;
use crate::error::errors::ErrorWrapper;
use crate::menu;
use crate::settings::Settings;
use crate::ui::ui::MenuChoice;
use crate::widget::StatefulWidgetType;
use crate::widget::stateful::dropdown_widget::get_resolution_dropdown_options;
use crate::widget::widgets::WidgetList;
use log::{error, info};

pub async fn start_menu<B: ratatui::backend::Backend + Send>(
    engine: &mut GameEngine<B>,
) -> Result<CommandResult<MenuResult>, ErrorWrapper> {
    engine.ui_wrapper.ui.hide_console();

    let is_game_running = engine.is_game_running();
    let mut command = MenuCommand {
        menu: menu::build_start_menu(is_game_running),
    };

    let command_state = CommandState {
        levels: &mut engine.levels,
        ui_wrapper: &mut engine.ui_wrapper,
        settings: engine.settings.clone(),
    };

    let result = command.execute(command_state).await;
    engine.ui_wrapper.ui.show_console();
    result
}

// Saves the widget values into the settings
pub fn handle_settings_menu_selection(
    settings: &mut Settings,
    widgets: WidgetList,
) -> Result<(), Error> {
    for widget in widgets.widgets {
        match widget {
            StatefulWidgetType::Boolean(b) => {
                let setting = settings
                    .bool_settings
                    .iter_mut()
                    .find(|x| x.name == b.get_name());
                if let Some(s) = setting {
                    s.value = b.value;
                }
            }
            StatefulWidgetType::Text(t) => {
                let setting = settings
                    .string_settings
                    .iter_mut()
                    .find(|x| x.name == t.get_name());
                if let Some(s) = setting {
                    s.value = t.get_input();
                }
            }
            StatefulWidgetType::Number(mut t) => {
                let setting = settings
                    .u32_settings
                    .iter_mut()
                    .find(|x| x.name == t.get_name());
                if let Some(s) = setting {
                    s.value = t.get_input() as u32;
                }
            }
            StatefulWidgetType::Dropdown(t) => {
                // Update the setting value from the widget
                let setting = settings
                    .dropdown_settings
                    .iter_mut()
                    .find(|x| x.name == t.get_name());
                if let Some(s) = setting {
                    let res_options = get_resolution_dropdown_options();
                    let resolution_option_chosen = res_options
                        .iter()
                        .find(|opt| opt.display_name == t.get_selection());
                    if let Some(resolution_option) = resolution_option_chosen {
                        info!("Resolution selected: {:?}", resolution_option.display_name);
                        s.value.chosen_option = resolution_option.clone();
                    } else {
                        error!("No resolution selected!")
                    }
                }
            }
            _ => {}
        }
    }

    Ok(())
}
