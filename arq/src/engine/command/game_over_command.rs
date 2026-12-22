/*
   Triggers the "Game Over" screen for when you die/escape the dungeon
*/
use ratatui::CompletedFrame;
use ratatui::layout::{Alignment, Rect};
use ratatui::prelude::Style;
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use termion::event::Key;
use crate::ErrorWrapper;
use crate::engine::command::command::Command;
use crate::engine::command::game_over_command::GameOverChoice::{EXIT, RESTART};
use crate::engine::command::menu_command::MenuCommand;
use crate::engine::event::ui::TerminalEventHandler;
use crate::map::position::Area;
use crate::terminal::terminal_manager::TerminalManager;
use crate::ui::ui::{MenuChoice, UI};
use crate::view::{GenericInputResult, InputResult};
use crate::widget::{Focusable, StatefulWidgetType};
use crate::widget::stateful::button_widget::{build_button, ButtonWidget};
use crate::widget::widgets::WidgetList;

pub struct GameOverCommand<'a, B: 'static + ratatui::backend::Backend> {
    message: String,
    terminal_manager: &'a mut TerminalManager<B>,
    terminal_event_handler: &'a mut TerminalEventHandler,
    widget_list: WidgetList,
}

pub enum GameOverChoice {
    RESTART,
    EXIT
}

impl<B: ratatui::backend::Backend + Send> Command<InputResult<GameOverChoice>> for GameOverCommand<'_, B> {
    async fn execute(&mut self) -> Result<InputResult<GameOverChoice>, ErrorWrapper> {
        // Select the first widget
        if self.widget_list.widgets.len() > 0 {
            self.widget_list.widgets[0].focus();
        }

        self.terminal_manager.terminal.clear()?;
        self.draw(None)?;

        let mut input_result = self.handle_input(None).await?;
        while !input_result.generic_input_result.done {
            input_result = self.handle_input(None).await?;
            self.draw(None)?;
        }

        return Ok(input_result);
    }
}

impl<'a, B: ratatui::backend::Backend + Send> GameOverCommand<'_, B> {
    pub fn new(
        message: String,
        terminal_manager: &'a mut TerminalManager<B>,
        terminal_event_handler: &'a mut TerminalEventHandler,
    ) -> GameOverCommand<'a, B> {
        let widget_list = WidgetList {
            widget_index: Some(0),
            widgets: vec![
                build_button(7, String::from("Restart")),
                build_button(7, String::from("Exit")),
            ],
        };

        GameOverCommand {
            message,
            terminal_manager,
            terminal_event_handler,
            widget_list
        }
    }

    fn draw(&mut self, _area: Option<Area>) -> Result<CompletedFrame<'_>, ErrorWrapper> {
        let paragraph = Paragraph::new(self.message.clone())
            .block(Block::default().borders(Borders::NONE))
            .style(Style::default()).alignment(Alignment::Center).wrap(Wrap { trim: true });

        let terminal = &mut self.terminal_manager.terminal;
        let widgets = &self.widget_list;
        return Ok(terminal.draw(|frame| {
            let frame_size = frame.size();
            let mut half_width = frame_size.width.clone() / 2;

            // Remove length of longest title
            if half_width >= 7 {
                half_width -= 7;
            }

            let half_height = frame_size.height.clone() / 2;
            let mut offset = 0;

            let frame_size = frame.size();
            let paragraph_size = Rect::new(0, frame_size.height / 4, frame_size.width, 2);
            frame.render_widget(paragraph, paragraph_size);

            for widget in widgets.widgets.iter() {
                let widget_area = Rect::new(half_width, half_height + offset.clone(), frame_size.width.clone() / 2, 1);
                match &widget{
                    StatefulWidgetType::Button(w) => {
                        frame.render_stateful_widget(ButtonWidget{}, widget_area, &mut w.clone());
                    },
                    _ => {}
                }
                offset += 1;
            }
        })?);
    }

    async fn handle_input(&mut self, input: Option<Key>) -> Result<InputResult<GameOverChoice>, ErrorWrapper> {
        let mut target_widget = None;
        match self.widget_list.widget_index {
            Some(idx) => {
                target_widget = Some(&mut self.widget_list.widgets[idx as usize]);
            },
            None => {}
        }

        let key = self.terminal_event_handler.next_key().await.expect("Should return Key input");
        match key {
            Key::Down => {
                self.widget_list.next_widget();
            },
            Key::Up => {
                self.widget_list.previous_widget();
            },
            crate::global_flags::ENTER_KEY => {
                match target_widget {
                    Some(widget) => {
                        match widget{
                            StatefulWidgetType::Button(button) => {
                                log::info!("Current widget: {}", button.get_name());
                                // TODO have internal result / name mappings
                                if button.get_name() == "Exit" {
                                    return Ok(InputResult { generic_input_result: GenericInputResult { done: true, requires_view_refresh: false }, view_specific_result: Some(EXIT)});
                                } else if button.get_name() == "Restart" {
                                    return Ok(InputResult { generic_input_result: GenericInputResult { done: true, requires_view_refresh: false }, view_specific_result: Some(RESTART)});
                                }
                            },
                            _ => {}
                        }
                    },
                    _ => {}
                }
            },
            _ => {}
        }

        return Ok(InputResult { generic_input_result: GenericInputResult { done: false, requires_view_refresh: false }, view_specific_result: None});
    }
}
