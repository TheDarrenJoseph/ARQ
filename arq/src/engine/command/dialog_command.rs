use log::error;
use ratatui::CompletedFrame;
use ratatui::prelude::{Color, Span, Style};
use ratatui::widgets::{Block, Borders, Paragraph};
use crate::engine::command::command::Command;
use crate::engine::command::game_over_command::{GameOverChoice, GameOverCommand};
use crate::engine::event::ui::TerminalEventHandler;
use crate::error::errors::ErrorWrapper;
use crate::map::position::{Area, Position};
use crate::terminal::terminal_manager::TerminalManager;
use crate::ui::ui_util::center_area;
use crate::view::{GenericInputResult, InputResult, MIN_RESOLUTION};
use crate::widget::widgets::WidgetList;

pub struct DialogCommand<'a, B: 'static + ratatui::backend::Backend> {
    message: String,
    terminal_manager: &'a mut TerminalManager<B>,
    terminal_event_handler: &'a mut TerminalEventHandler
}

impl<B: ratatui::backend::Backend + Send> Command<InputResult<()>> for DialogCommand<'_, B> {
    async fn execute(&mut self) -> Result<InputResult<()>, ErrorWrapper> {
        self.draw(None).expect("The dialog view should have been drawn.");
        self.terminal_event_handler.next_key().await.expect("Should return Key input");
        Ok(InputResult {
            generic_input_result: GenericInputResult { done: false, requires_view_refresh: false },
            view_specific_result: None
        })
    }
}

impl<'a, B: ratatui::backend::Backend + Send> DialogCommand<'_, B> {
    pub fn new(
        message: String,
        terminal_manager: &'a mut TerminalManager<B>,
        terminal_event_handler: &'a mut TerminalEventHandler,
    ) -> DialogCommand<'a, B> {
        DialogCommand {
            message,
            terminal_manager,
            terminal_event_handler
        }
    }

    fn draw(&mut self, _area: Option<Area>) -> Result<CompletedFrame<'_>, ErrorWrapper> {
        let message = self.message.clone();
        self.terminal_manager.clear_screen().expect("The screen should have been cleared");
        return Ok(self.terminal_manager.terminal.draw(|frame| {

            // First check for the minimum space and center the dialog
            let centered_area_result = center_area(MIN_RESOLUTION.to_rect(), frame.size(), MIN_RESOLUTION);
            if let Ok(area) = centered_area_result {
                let block = Block::default()
                    .borders(Borders::ALL)
                    .style(Style::default().bg(Color::Black));
                frame.render_widget(block, area.to_rect());

                let paragraph = Paragraph::new(Span::from(message.clone()));

                let message_area = Area::new(
                    Position::new(area.start_position.x + 2, area.start_position.y + 2),
                    1,
                    area.width / 2
                );
                frame.render_widget(paragraph, message_area.to_rect());

                let enter_text = String::from("[Enter]");
                let paragraph = Paragraph::new(Span::from(enter_text.clone()));

                let message_start_x = (area.width + area.start_position.x) / 2 - enter_text.len() as u16;
                let message_start_y = area.height + area.start_position.y - 1;
                let message_area = Area::new(
                    Position::new(message_start_x, message_start_y),
                    enter_text.len() as u16,
                    1
                );
                frame.render_widget(paragraph, message_area.to_rect());
            } else {
                let err = centered_area_result.err().unwrap();
                error!("{}", err);
                // TODO update views to be able to return Error
            }
        }).expect("The dialog view should have been drawn!"));
    }
}