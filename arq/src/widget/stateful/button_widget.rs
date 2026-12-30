use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::widgets::StatefulWidget;

use crate::widget::StatefulWidgetType;

#[derive(Clone, Debug)]
pub struct ButtonWidget {}

#[derive(Clone, Debug)]
pub struct ButtonState {
    pub selected: bool,
    length: i8,
    name: String,
}

pub fn build_button(length: i8, name: String) -> StatefulWidgetType {
    StatefulWidgetType::Button(ButtonState {
        selected: false,
        length,
        name,
    })
}

impl ButtonState {
    pub fn get_name(&self) -> String {
        self.name.clone()
    }
}

impl StatefulWidget for ButtonWidget {
    type State = ButtonState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        buf.set_string(
            area.left(),
            area.top(),
            state.name.clone(),
            Style::default(),
        );
        if state.selected {
            buf.set_string(
                area.left(),
                area.top(),
                state.name.clone(),
                Style::default().add_modifier(Modifier::REVERSED | Modifier::UNDERLINED),
            );
        }
    }
}
