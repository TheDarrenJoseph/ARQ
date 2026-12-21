use crate::menu::Selection;
use crate::menu::ToList;
use std::convert::TryFrom;
use crate::menu::Menu;
use termion::input::TermRead;
use crate::view::{verify_display_size, GenericInputResult, InputResult, View};
use std::io;
use log::info;
use ratatui::CompletedFrame;
use ratatui::layout::Rect;
use ratatui::widgets::ListState;
use termion::event::Key;
use tokio::net::unix::uid_t;
use crate::engine::command::command::Command;
use crate::engine::event::event::UIEventHandler;
use crate::engine::event::ui::{TerminalEventHandler, UIEvent};
use crate::engine::game_engine::GameEngine;
use crate::engine::level::Level;
use crate::error::errors::ErrorWrapper;
use crate::input::KeyInputResolver;
use crate::map::position::Area;
use crate::terminal::terminal_manager::TerminalManager;
use crate::ui::ui::{MenuChoice, UI};
use crate::ui::ui::MenuChoice::PlayOrResume;
use crate::ui::ui_areas::UI_AREA_NAME_MAIN;
use crate::ui::ui_layout::LayoutType;
use crate::view::game_over_view::GameOverChoice;
use crate::widget::stateful::form_widget::{FormWidget, FormWidgetData};
use crate::widget::widgets::{build_settings_widgets, WidgetList};


/*
    Handles both the game start and pause menus
 */
pub struct MenuCommand<'a, B: 'static + ratatui::backend::Backend> {
    pub engine: &'a mut GameEngine<B>,
    pub menu : Menu
}

impl<B: ratatui::backend::Backend + Send> Command<Option<MenuChoice>> for MenuCommand<'_, B> {
    async fn start(&mut self) ->  Result<Option<MenuChoice>, ErrorWrapper> {
        self.engine.update_from_settings().expect("Failed to update from settings");
        let game_running= self.engine.is_game_running();
        self.engine.ui_wrapper.clear_screen()?;

        // Hide additional widgets when paused
        self.engine.ui_wrapper.ui.render_additional = false;

        loop {
            self.draw(None)?;

            let menu_choice : Option<MenuChoice> = Some(self.handle_start_menu_selection()?);

            if let Some(ref choice) = menu_choice {
                match choice {
                    MenuChoice::PlayOrResume => {
                        // Let the engine handle this
                        return Ok(Some(choice.clone()));
                    },
                    MenuChoice::Settings => {
                        info!("Showing settings..");

                        let widgets = build_settings_widgets(&self.engine.settings);
                        let mut form_widget_data = FormWidgetData {
                            widget_list: WidgetList {
                                widgets,
                                widget_index: Some(0)
                            }
                        };
                        self.show_form(&mut form_widget_data).await?;

                        let widgets = form_widget_data.widget_list;
                        crate::engine::engine_helpers::menu::handle_settings_menu_selection(&mut self.engine.settings, widgets)?;

                        // Ensure we're using any changes to the settings
                        self.engine.update_from_settings()?;
                    },
                    MenuChoice::Info => {
                        info!("Showing info..");
                        let _ui = &mut self.engine.ui_wrapper.ui;
                        self.engine.ui_wrapper.draw_info()?;
                        io::stdin().keys().next();
                    },
                    MenuChoice::Quit => {
                        // Let the engine handle this
                        return Ok(Some(MenuChoice::Quit));
                    }
                }
            }
        }
    }
}

impl<B: ratatui::backend::Backend + Send> MenuCommand<'_, B> {

    fn draw(&mut self, _area: Option<Area>) -> Result<CompletedFrame<'_>, ErrorWrapper> {
        let ui = &mut self.engine.ui_wrapper.ui;
        verify_display_size::<B>(&mut self.engine.ui_wrapper.terminal_manager);

        // TODO hookup a full-screen area for this
        let ui_areas = ui.ui_layout.as_mut().unwrap().get_ui_areas(LayoutType::SingleMainWindow);
        let main_area_result = ui_areas.get_area(UI_AREA_NAME_MAIN).unwrap();

        let menu = &self.menu;
        let menu_selection = self.menu.selection;
        Ok(self.engine.ui_wrapper.terminal_manager.terminal.draw(move |frame| {
            let mut menu_list_state = ListState::default();
            menu_list_state.select(Some(menu_selection));
            let area = main_area_result.area;
            let menu_size = Rect::new(4, 4, area.width / 2, u16::try_from(menu.menu_titles.len()).unwrap());
            let menu_list = menu.to_list();
            frame.render_stateful_widget(menu_list, menu_size, &mut menu_list_state);
        })?)
    }

    fn handle_start_menu_selection(&mut self) -> Result<MenuChoice, ErrorWrapper> {
        loop {
            let start_menu_mut = &mut self.menu;

            let last_selection = start_menu_mut.selection;
            let key = io::stdin().keys().next().unwrap().unwrap();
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
                self.draw(None)?;
            }
        }
    }

   async fn show_form(&mut self, data: &mut FormWidgetData) -> Result<(), ErrorWrapper> {
        let terminal = &mut self.engine.ui_wrapper.terminal_manager.terminal;
       let mut event_handler = TerminalEventHandler::new();
       let event_thread_data = event_handler.spawn_thread();

       let mut running = true;
       loop {
            terminal.draw(|frame| {
                frame.render_stateful_widget(FormWidget::new(), frame.area(), data)
            })?;

           if let Some(e) = event_handler.receiver.recv().await {
               data.handle_event(e.clone()).await;
               match e {
                   UIEvent::Termion(termion_event) => {
                       match termion_event {
                           termion::event::Event::Key(key) => {
                               match key {
                                   Key::Esc => {
                                       return Ok(())
                                   }
                                   _ => {
                                   }
                               }
                           },
                           _ => {}
                       }
                   },
                   _ => {}
               }
           } else {
               info !("[menu_command] UIEvent receiver returned None!");
               return Ok(())
           }
        }
    }
}
