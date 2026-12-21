use crate::engine::event::event::UIEventHandler;
use crate::engine::event::ui::UIEvent;
use crate::view::{resolve_input, GenericInputResult, InputResult};
use crate::widget::stateful::boolean_widget::BooleanToggleWidget;
use crate::widget::stateful::dropdown_widget::DropdownInputWidget;
use crate::widget::stateful::number_widget::NumberInputWidget;
use crate::widget::stateful::text_widget::TextInputWidget;
use crate::widget::widgets::WidgetList;
use crate::widget::StatefulWidgetType;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::StatefulWidget;
use termion::event::Key;

#[derive(Debug, Clone)]
pub struct FormWidget {}

impl FormWidget {
    pub(crate) fn new() -> FormWidget {
        FormWidget {}
    }
}

#[derive(Debug, Clone)]
pub struct FormWidgetData {
    pub widget_list: WidgetList,
}

impl StatefulWidget for FormWidget {
    type State = FormWidgetData;

    fn render(mut self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        let mut offset = 0;
        for widget in state.widget_list.widgets.iter_mut() {
            let widget_area = Rect::new(5, 5 + offset.clone(), area.width.clone() / 2, 1);
            match widget {
                StatefulWidgetType::Text(w) => {
                    TextInputWidget {}.render(widget_area, buf, &mut w.clone());
                }
                StatefulWidgetType::Boolean(w) => {
                    BooleanToggleWidget {}.render(widget_area, buf, &mut w.clone());
                }
                StatefulWidgetType::Number(w) => {
                    NumberInputWidget {}.render(widget_area, buf, &mut w.clone());
                }
                StatefulWidgetType::Dropdown(w) => {
                    DropdownInputWidget {}.render(widget_area, buf, &mut w.clone());
                }
                _ => {}
            }
            offset += 1;
        }
    }
}

impl UIEventHandler for FormWidgetData {
    async fn handle_event(&mut self, ui_event: UIEvent) {
        let mut target_widget = None;
        match self.widget_list.widget_index {
            Some(idx) => {
                target_widget = Some(&mut self.widget_list.widgets[idx as usize]);
            }
            None => {}
        }

        match target_widget {
            Some(widget) => {
                match ui_event {
                    UIEvent::Termion(termion_event) => {
                        match termion_event {
                            termion::event::Event::Key(key) => {
                                match key {
                                    Key::Down => {
                                        // Check for anything currently busy with focus
                                        match widget {
                                            StatefulWidgetType::Dropdown(state) => {
                                                if state.is_showing_options() {
                                                    state.select_next();
                                                    return;
                                                }
                                            }
                                            _ => {}
                                        }
                                        // Move down to the next widget in the form
                                        self.widget_list.next_widget();
                                    }
                                    Key::Up => {
                                        // Check for anything currently busy with focus
                                        match widget {
                                            StatefulWidgetType::Dropdown(state) => {
                                                if state.is_showing_options() {
                                                    state.select_previous();
                                                    return;
                                                }
                                            }
                                            _ => {}
                                        }
                                        self.widget_list.previous_widget();
                                    }
                                    crate::global_flags::ENTER_KEY => match widget {
                                        StatefulWidgetType::Boolean(state) => {
                                            state.value = !state.value;
                                        }
                                        StatefulWidgetType::Dropdown(state) => {
                                            state.toggle_show();
                                        }
                                        _ => {}
                                    },
                                    Key::Backspace => match widget {
                                        StatefulWidgetType::Text(state) => {
                                            state.delete_char();
                                        }
                                        _ => {}
                                    },
                                    Key::Esc => {
                                        return;
                                    }
                                    Key::Char(c) => match widget {
                                        StatefulWidgetType::Text(state) => {
                                            state.add_char(c);
                                            log::info!(
                                                "Widget state input is: {}",
                                                state.get_input()
                                            );
                                        }
                                        _ => {}
                                    },
                                    Key::Left => match widget {
                                        StatefulWidgetType::Number(state) => {
                                            if state.editable {
                                                state.decrement()
                                            }
                                        }
                                        _ => {}
                                    },
                                    Key::Right => match widget {
                                        StatefulWidgetType::Number(state) => {
                                            if state.editable {
                                                state.increment()
                                            }
                                        }
                                        _ => {}
                                    },
                                    _ => {}
                                }
                            },
                            _ => {}
                        }
                    },
                    UIEvent::Tick | UIEvent::AppEvent(_) => {}
                }
            },
            None => {}
        }
    }
}
