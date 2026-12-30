use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::widgets::StatefulWidget;

use crate::widget::{StatefulWidgetType, build_buffer};

#[derive(Clone, Debug)]
pub struct NumberInputWidget {}

#[derive(Clone, Debug)]
pub struct NumberInputState {
    pub selected: bool,
    pub editable: bool,
    length: i8,
    input: i32,
    min: i32,
    max: i32,
    name: String,
    input_padding: i8,
}

pub fn build_number_input(
    editable: bool,
    length: i8,
    name: String,
    input_padding: i8,
) -> StatefulWidgetType {
    StatefulWidgetType::Number(NumberInputState {
        selected: false,
        editable,
        length,
        input: 0,
        min: 0,
        max: 100,
        name,
        input_padding,
    })
}

pub fn build_number_input_with_value(
    editable: bool,
    input: i32,
    length: i8,
    name: String,
    input_padding: i8,
) -> StatefulWidgetType {
    StatefulWidgetType::Number(NumberInputState {
        selected: false,
        editable,
        length,
        input,
        min: 0,
        max: 100,
        name,
        input_padding,
    })
}

impl NumberInputState {
    pub fn increment(&mut self) {
        if self.input < self.max {
            self.input += 1;
        }
    }

    pub fn decrement(&mut self) {
        if self.input > self.min {
            self.input -= 1;
        }
    }
    pub fn get_input(&mut self) -> i32 {
        self.input.clone()
    }

    pub fn set_input(&mut self, input: i32) {
        if input >= self.min && self.input <= self.max {
            self.input = input
        }
    }

    pub fn get_max(&mut self) -> i32 {
        self.max.clone()
    }

    pub fn set_max(&mut self, max: i32) {
        if max > self.min {
            self.max = max;
        }
    }

    pub fn get_name(&self) -> String {
        self.name.clone()
    }
}

impl StatefulWidget for NumberInputWidget {
    type State = NumberInputState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        buf.set_string(
            area.left(),
            area.top(),
            state.name.clone(),
            Style::default(),
        );
        let input_start_index = area.left() + state.name.len() as u16 + state.input_padding as u16;
        let input_text = if state.editable {
            "<- ".to_string() + &state.input.clone().to_string() + &" ->".to_string()
        } else {
            state.input.clone().to_string()
        };
        let input_buffer = build_buffer(input_text.len() as i8, input_text);
        let style = if state.selected {
            Style::default().add_modifier(Modifier::REVERSED)
        } else {
            Style::default()
        };
        buf.set_string(input_start_index, area.top(), input_buffer, style);
    }
}
