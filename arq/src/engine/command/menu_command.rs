use crate::engine::command::CommandState;
use crate::engine::command::command::{Command, CommandIntent, CommandResult};
use crate::engine::event::event::UIEventHandler;
use crate::engine::event::ui::UIEvent;
use crate::engine::game_engine::GameEngine;
use crate::error::errors::ErrorWrapper;
use crate::map::position::Area;
use crate::menu::Menu;
use crate::menu::Selection;
use crate::menu::ToList;
use crate::settings::Settings;
use crate::ui::ui::MenuChoice;
use crate::ui::ui_areas::UI_AREA_NAME_MAIN;
use crate::ui::ui_layout::LayoutType;
use crate::ui::ui_util::verify_display_size;
use crate::widget::stateful::form_widget::{FormWidget, FormWidgetData};
use crate::widget::widgets::{WidgetList, build_settings_widgets};
use crossterm::event::{Event, KeyCode};
use log::info;
use ratatui::backend::Backend;
use ratatui::layout::Rect;
use ratatui::widgets::ListState;
use std::convert::TryFrom;

/*
   Handles both the game start and pause menus
*/
pub struct MenuCommand {
    pub menu: Menu,
}

#[derive(Clone)]
pub struct MenuResult {
    pub menu_choice: Option<MenuChoice>,
    pub side_effect: MenuSideEffect,
}

#[derive(Clone)]
pub enum MenuSideEffect {
    Nothing,
    EngineSettingsModified(Settings),
}

impl<B: ratatui::backend::Backend + Send + 'static> Command<MenuResult, B> for MenuCommand {
    async fn execute(
        &mut self,
        mut state: CommandState<'_, B>,
    ) -> Result<CommandResult<MenuResult>, ErrorWrapper> {
        loop {
            self.draw(&mut state)?;

            let choice = self.handle_start_menu_selection(&mut state).await?;
            let menu_choice: Option<MenuChoice> = Some(choice);

            if let Some(ref choice) = menu_choice {
                match choice {
                    MenuChoice::PlayOrResume => {
                        // Let the engine handle this
                        return Ok(CommandResult {
                            result: MenuResult {
                                menu_choice: Some(choice.clone()),
                                side_effect: MenuSideEffect::Nothing,
                            },
                            command_intent: CommandIntent::Done,
                        });
                    }
                    MenuChoice::Settings => {
                        info!("Showing settings..");

                        let widgets = build_settings_widgets(&state.settings);
                        let mut form_widget_data = FormWidgetData {
                            widget_list: WidgetList {
                                widgets,
                                widget_index: Some(0),
                            },
                        };
                        self.show_form(&mut form_widget_data, &mut state).await?;

                        let widgets = form_widget_data.widget_list;
                        crate::engine::engine_helpers::menu::handle_settings_menu_selection(
                            &mut state.settings,
                            widgets,
                        )?;

                        // Ensure we're using any changes to the settings
                        return Ok(CommandResult {
                            result: MenuResult {
                                menu_choice: None,
                                side_effect: MenuSideEffect::EngineSettingsModified(state.settings),
                            },
                            command_intent: CommandIntent::Done,
                        });
                    }
                    MenuChoice::Info => {
                        info!("Showing info..");
                        state.ui_wrapper.draw_info()?;
                        state
                            .ui_wrapper
                            .terminal_event_handler
                            .next_key()
                            .await
                            .expect("Should return Key input");
                    }
                    MenuChoice::Quit => {
                        // Let the engine handle this
                        return Ok(CommandResult {
                            result: MenuResult {
                                menu_choice: Some(MenuChoice::Quit),
                                side_effect: MenuSideEffect::Nothing,
                            },
                            command_intent: CommandIntent::Done,
                        });
                    }
                }
            }
        }
    }
}

impl MenuCommand {
    fn draw<B: Backend>(&mut self, state: &mut CommandState<'_, B>) -> Result<(), ErrorWrapper> {
        let ui = &mut state.ui_wrapper.ui;
        verify_display_size::<B>(&mut state.ui_wrapper.terminal_manager);

        // TODO hookup a full-screen area for this
        let ui_areas = ui
            .ui_layout
            .as_mut()
            .unwrap()
            .get_ui_areas(LayoutType::SingleMainWindow);
        let main_area_result = ui_areas.get_area(UI_AREA_NAME_MAIN).unwrap();

        let menu = &self.menu;
        let menu_selection = self.menu.selection;

        state.ui_wrapper.terminal_manager.draw(move |frame| {
            let mut menu_list_state = ListState::default();
            menu_list_state.select(Some(menu_selection));
            let area = main_area_result.area;
            let menu_size = Rect::new(
                4,
                4,
                area.width / 2,
                u16::try_from(menu.menu_titles.len()).unwrap(),
            );
            let menu_list = menu.to_list();
            frame.render_stateful_widget(menu_list, menu_size, &mut menu_list_state);
        })?;
        Ok(())
    }

    async fn handle_start_menu_selection<B: Backend>(
        &mut self,
        state: &mut CommandState<'_, B>,
    ) -> Result<MenuChoice, ErrorWrapper> {
        loop {
            let start_menu_mut = &mut self.menu;

            let last_selection = start_menu_mut.selection;

            let key = state
                .ui_wrapper
                .terminal_event_handler
                .next_key()
                .await
                .expect("Should return Key input");
            start_menu_mut.handle_input(key);
            let selection = start_menu_mut.selection;
            //debug!("Selected menu item: {}", selection);

            if start_menu_mut.selected {
                if let Ok(x) = MenuChoice::try_from(selection) {
                    return Ok(x);
                }
            }

            if last_selection != selection {
                //debug!("Selection changed to: {}", selection);
                self.draw(state)?;
            }
        }
    }

    async fn show_form<B: Backend>(
        &mut self,
        data: &mut FormWidgetData,
        state: &mut CommandState<'_, B>,
    ) -> Result<(), ErrorWrapper> {
        let terminal = &mut state.ui_wrapper.terminal_manager.terminal;
        let _running = true;
        loop {
            terminal
                .draw(|frame| frame.render_stateful_widget(FormWidget::new(), frame.area(), data))
                .map_err(ErrorWrapper::from_backend_error)?;

            if let Some(e) = state
                .ui_wrapper
                .terminal_event_handler
                .receiver
                .recv()
                .await
            {
                data.handle_event(e.clone()).await;
                match e {
                    UIEvent::Terminal(terminal_event) => match terminal_event {
                        Event::Key(ke) => match ke.code {
                            KeyCode::Esc => return Ok(()),
                            _ => {}
                        },
                        _ => {}
                    },
                    _ => {}
                }
            } else {
                info!("[menu_command] UIEvent receiver returned None!");
                return Ok(());
            }
        }
    }
}
