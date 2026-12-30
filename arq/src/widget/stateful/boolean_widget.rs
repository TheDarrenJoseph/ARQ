use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::widgets::StatefulWidget;

use crate::widget::StatefulWidgetType;

#[derive(Clone, Debug)]
pub struct BooleanToggleWidget {}

#[derive(Clone, Debug)]
pub struct BooleanState {
    pub selected: bool,
    pub value: bool,
    length: i8,
    name: String,
}

pub fn build_boolean_widget(length: i8, name: String, value: bool) -> StatefulWidgetType {
    StatefulWidgetType::Boolean(BooleanState {
        selected: false,
        value,
        length,
        name,
    })
}

impl BooleanState {
    pub fn get_name(&self) -> String {
        self.name.clone()
    }
}

impl StatefulWidget for BooleanToggleWidget {
    type State = BooleanState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        let value = if state.value {
            String::from("ENABLED")
        } else {
            String::from("DISABLED")
        };

        let text = format!("{} {}", state.name.clone(), value);
        if state.selected {
            buf.set_string(
                area.left(),
                area.top(),
                text,
                Style::default().fg(Color::Red),
            );
        } else {
            buf.set_string(area.left(), area.top(), text, Style::default());
        }
    }
}
