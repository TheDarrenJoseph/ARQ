use crate::engine::command::CommandState;
use crate::engine::command::command::{Command, CommandResult};
use crate::engine::event::ui::TerminalEventHandler;
use crate::error::errors::ErrorWrapper;
use crate::map::position::{Area, Position};
use crate::terminal::terminal_manager::TerminalManager;
use crate::ui::ui_util::center_area;
use crate::view::MIN_RESOLUTION;
use log::error;
use ratatui::CompletedFrame;
use ratatui::backend::Backend;
use ratatui::prelude::{Color, Span, Style};
use ratatui::widgets::{Block, Borders, Paragraph};

pub struct DialogCommand {
    message: String,
}

impl<B: ratatui::backend::Backend + Send + 'static> Command<(), B> for DialogCommand {
    async fn execute(
        &mut self,
        mut state: CommandState<'_, B>,
    ) -> Result<CommandResult<()>, ErrorWrapper> {
        self.draw(&mut state)
            .expect("The dialog view should have been drawn.");
        state
            .ui_wrapper
            .terminal_event_handler
            .next_key()
            .await
            .expect("Should return Key input");
        Ok(CommandResult::for_continue(()))
    }
}

impl DialogCommand {
    pub fn new(message: String) -> DialogCommand {
        DialogCommand { message }
    }

    fn draw<'b, B: Backend>(
        &mut self,
        state: &mut CommandState<'b, B>,
    ) -> Result<(), ErrorWrapper> {
        let terminal_manager = &mut state.ui_wrapper.terminal_manager;
        let message = self.message.clone();
        terminal_manager
            .draw(|frame| {
                // First check for the minimum space and center the dialog
                let centered_area_result =
                    center_area(MIN_RESOLUTION.to_rect(), frame.area(), MIN_RESOLUTION);
                if let Ok(area) = centered_area_result {
                    let block = Block::default()
                        .borders(Borders::ALL)
                        .style(Style::default().bg(Color::Black));
                    frame.render_widget(block, area.to_rect());

                    let paragraph = Paragraph::new(Span::from(message.clone()));

                    let message_area = Area::new(
                        Position::new(area.start_position.x + 2, area.start_position.y + 2),
                        1,
                        area.width / 2,
                    );
                    frame.render_widget(paragraph, message_area.to_rect());

                    let enter_text = String::from("[Enter]");
                    let paragraph = Paragraph::new(Span::from(enter_text.clone()));

                    let message_start_x =
                        (area.width + area.start_position.x) / 2 - enter_text.len() as u16;
                    let message_start_y = area.height + area.start_position.y - 1;
                    let message_area = Area::new(
                        Position::new(message_start_x, message_start_y),
                        enter_text.len() as u16,
                        1,
                    );
                    frame.render_widget(paragraph, message_area.to_rect());
                } else {
                    let err = centered_area_result.err().unwrap();
                    error!("{}", err);
                    // TODO update views to be able to return Error
                }
            })
            .expect("The dialog view should have been drawn!");

        Ok(())
    }
}
