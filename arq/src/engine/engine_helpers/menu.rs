use std::future::Future;
use std::io;
use std::io::Error;
use std::pin::Pin;

use log::{error, info};
use termion::input::TermRead;
use crate::engine::command::command::Command;
use crate::engine::game_engine::GameEngine;
use crate::engine::command::menu_command::MenuCommand;
use crate::error::errors::ErrorWrapper;
use crate::menu;
use crate::settings::Settings;
use crate::ui::ui::MenuChoice;
use crate::view::game_over_view::GameOverChoice;
use crate::view::settings_menu_view::SettingsMenuView;
use crate::view::View;
use crate::widget::stateful::dropdown_widget::get_resolution_dropdown_options;
use crate::widget::widgets::{build_settings_widgets, WidgetList};
use crate::widget::StatefulWidgetType;

pub async fn menu_command<B: ratatui::backend::Backend + Send>(engine: &mut GameEngine<B>) -> Result<Option<MenuChoice>, ErrorWrapper> {
    engine.ui_wrapper.clear_screen()?;
    engine.ui_wrapper.ui.hide_console();

    let is_game_running = engine.is_game_running();
    let mut command = MenuCommand { engine, menu: menu::build_start_menu(is_game_running) };

    if let Some(smc) = command.start().await? {
        engine.ui_wrapper.ui.show_console();
        engine.ui_wrapper.clear_screen()?;
        return Ok(Some(smc));
    }

    engine.ui_wrapper.ui.show_console();
    engine.ui_wrapper.clear_screen()?;
    Ok(None)
}



// Saves the widget values into the settings
pub fn handle_settings_menu_selection(settings: &mut Settings, widgets: WidgetList) -> Result<(), Error> {

    for widget in widgets.widgets {
        match widget {
            StatefulWidgetType::Boolean(b) => {
                let setting = settings.bool_settings.iter_mut().find(|x| x.name == b.get_name());
                if let Some(s) = setting {
                    s.value = b.value;
                }
            },
            StatefulWidgetType::Text(t) => {
                let setting = settings.string_settings.iter_mut().find(|x| x.name == t.get_name());
                if let Some(s) = setting {
                    s.value = t.get_input();
                }
            },
            StatefulWidgetType::Number(mut t) => {
                let setting = settings.u32_settings.iter_mut().find(|x| x.name == t.get_name());
                if let Some(s) = setting {
                    s.value = t.get_input() as u32;
                }
            },
            StatefulWidgetType::Dropdown(t) => {
                // Update the setting value from the widget
                let setting = settings.dropdown_settings.iter_mut().find(|x| x.name == t.get_name());
                if let Some(s) = setting {
                    let res_options = get_resolution_dropdown_options();
                    let resolution_option_chosen = res_options.iter().find(|opt| opt.display_name == t.get_selection());
                    if let Some(resolution_option) = resolution_option_chosen {
                        info!("Resolution selected: {:?}", resolution_option.display_name);
                        s.value.chosen_option = resolution_option.clone();
                    } else {
                        error!("No resolution selected!")
                    }
                }
            },
            _ => {}
        }
    }

    Ok(())
}

