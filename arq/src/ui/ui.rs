use crate::engine::level::Level;
use crate::map::position::Area;
use crate::ui::resolution::Resolution;
use crate::ui::ui::UIViewMode::Map;
use crate::ui::ui_areas::{UI_AREA_NAME_CONSOLE, UI_AREA_NAME_MAIN};
use crate::ui::ui_layout::{LayoutType, UILayout};
use crate::widget::stateful::character_info_widget::CharacterInfoWidgetData;
use crate::widget::stateful::container_widget::WorldContainerWidgetData;
use crate::widget::stateful::map_widget::MapWidget;
use crate::widget::{StandardWidgetType, StatefulWidgetType};
use log::debug;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};

pub struct UI {
    pub render_additional: bool,
    console_visible: bool,
    stateful_widgets: Vec<StatefulWidgetType>,
    standard_widgets: Vec<StandardWidgetType>,
    frame_size: Option<Area>,
    pub ui_layout: Option<UILayout>,
}

#[derive(Clone)]
pub enum MenuChoice {
    PlayOrResume,
    Settings,
    Info,
    Quit,
}

pub fn build_ui() -> UI {
    UI {
        frame_size: None,
        render_additional: false,
        console_visible: false,
        stateful_widgets: Vec::new(),
        standard_widgets: Vec::new(),
        ui_layout: None,
    }
}

impl std::convert::TryFrom<usize> for MenuChoice {
    type Error = String;

    fn try_from(val: usize) -> Result<Self, Self::Error> {
        match val {
            0 => Ok(MenuChoice::PlayOrResume),
            1 => Ok(MenuChoice::Settings),
            2 => Ok(MenuChoice::Info),
            3 => Ok(MenuChoice::Quit),
            _ => Err("Failed to convert to StartMenuChoice".to_string()),
        }
    }
}

pub enum SettingsMenuChoice {
    FogOfWar,
    Quit,
}

pub enum UIViewMode {
    LoadingScreen(),
    Map(), // The default view mode
    Container(WorldContainerWidgetData),
    CharacterInfo(CharacterInfoWidgetData),
}

impl std::convert::TryFrom<usize> for SettingsMenuChoice {
    type Error = String;

    fn try_from(val: usize) -> Result<Self, Self::Error> {
        match val {
            0 => Ok(SettingsMenuChoice::FogOfWar),
            1 => Ok(SettingsMenuChoice::Quit),
            _ => Err("Failed to convert to StartMenuChoice".to_string()),
        }
    }
}

pub trait Draw {
    fn draw_info(&mut self, frame: &mut ratatui::Frame<'_>);
    fn draw_console(&mut self, frame: &mut ratatui::Frame<'_>);
    fn draw_map_screen(&mut self, level: &mut Level, frame: &mut ratatui::Frame);
    fn draw_standard_widgets(&mut self, frame: &mut ratatui::Frame);
    fn draw_loading_screen(&mut self, frame: &mut ratatui::Frame);
    fn draw_container_widgets(
        &mut self,
        container: &mut WorldContainerWidgetData,
        frame: &mut ratatui::Frame,
    );
    fn draw_character_info(
        &mut self,
        widget_data: &mut CharacterInfoWidgetData,
        frame: &mut ratatui::Frame,
    );
}

fn build_main_block<'a>() -> Block<'a> {
    Block::default()
        .borders(Borders::ALL)
        //.title("||ARQ -- ASCII Roguelike Quester||")
        .style(Style::default().bg(Color::Black))
}

impl UI {
    pub fn init(&mut self, frame_area: Area) {
        let resolution = Resolution::new(frame_area.width, frame_area.height);
        self.frame_size = Some(frame_area);
        if self.ui_layout.is_none() {
            self.ui_layout = Some(UILayout::new(resolution));
        }
    }

    pub fn re_init(&mut self, frame_area: Area) {
        let resolution = Resolution::new(frame_area.width, frame_area.height);
        self.frame_size = Some(frame_area);
        let mut ui_layout = UILayout::new(resolution);
        ui_layout.rebuild_areas(frame_area.to_rect());
        self.ui_layout = Some(ui_layout);
    }

    /*
       Draws the "base" UI that's visible by default:
       1. The "main" window / main block (This does not put content inside this block, it's just an empty bordered window)
       2. The console window at the bottom of the screen
       3. Stat bars and command usage hints (additional widgets)
    */
    pub fn render<'a>(
        &mut self,
        level: Option<Level>,
        view_mode: UIViewMode,
        frame: &mut ratatui::Frame<'_>,
    ) {
        let ui_layout = self
            .ui_layout
            .as_mut()
            .ok_or("Failed to get ui_layout, has it been initialised?")
            .unwrap();
        let areas = ui_layout.get_or_build_areas(frame.area(), LayoutType::StandardSplit);
        if let Some(main) = areas.get_area(UI_AREA_NAME_MAIN) {
            let main_area = main.area;
            let main_block = build_main_block();
            {
                frame.render_widget(main_block, main_area.to_rect());
            }
        }

        // Render any major stateful widgets
        // if let Some(mut level) = level {
        //     self.draw_level_widgets(&mut level, frame);
        // }
        match view_mode {
            UIViewMode::LoadingScreen() => {
                self.draw_loading_screen(frame);
            }
            UIViewMode::Map() => {
                if let Some(mut l) = level {
                    self.draw_map_screen(&mut l, frame);
                }
            }
            UIViewMode::Container(mut widget_data) => {
                self.draw_container_widgets(&mut widget_data, frame);
            }
            UIViewMode::CharacterInfo(mut widget_data) => {
                self.draw_character_info(&mut widget_data, frame);
            }
        }

        if self.console_visible {
            self.draw_console(frame);
        }

        if self.render_additional {
            self.draw_standard_widgets(frame);
        }
    }

    fn clear_widgets(&mut self) {
        self.stateful_widgets.clear();
        self.standard_widgets.clear();
    }

    pub fn show_console(&mut self) {
        self.console_visible = true;
    }

    pub fn hide_console(&mut self) {
        self.console_visible = false;
    }

    /*
       Updates the buffer that is written to console on each rendering of the UI
    */
    pub fn set_console_buffer(&mut self, input: String) {
        let widget_count = self.stateful_widgets.len();
        if widget_count > 0 {
            for widget in self.stateful_widgets.iter_mut() {
                match widget {
                    // Render the container choice selection pop-up window
                    StatefulWidgetType::Console(console_input_state) => {
                        console_input_state.set_input(input.clone());
                    }
                    _ => {}
                }
            }
        }
    }

    pub fn clear_console_buffer(&mut self) {
        let widget_count = self.stateful_widgets.len();
        if widget_count > 0 {
            for widget in self.stateful_widgets.iter_mut() {
                match widget {
                    // Render the container choice selection pop-up window
                    StatefulWidgetType::Console(console_input_state) => {
                        console_input_state.set_input(String::new());
                    }
                    _ => {}
                }
            }
        }
    }

    pub fn get_standard_widgets(&self) -> &Vec<StandardWidgetType> {
        &self.standard_widgets
    }

    pub fn get_standard_widgets_mut(&mut self) -> &mut Vec<StandardWidgetType> {
        &mut self.standard_widgets
    }

    pub fn add_standard_widget(&mut self, widget: StandardWidgetType) {
        self.standard_widgets.push(widget);
    }

    pub fn get_stateful_widgets_mut(&mut self) -> &mut Vec<StatefulWidgetType> {
        &mut self.stateful_widgets
    }

    pub fn add_stateful_widget(&mut self, widget: StatefulWidgetType) {
        self.stateful_widgets.push(widget);
    }

    pub fn find_map_widget(&self) -> Option<&MapWidget> {
        let widget_count = self.stateful_widgets.len();
        if widget_count > 0 {
            let mut _offset = 0;
            for widget in self.stateful_widgets.iter() {
                match widget {
                    StatefulWidgetType::Map(map_widget) => return Some(map_widget),
                    _ => {}
                }
                _offset += 1;
            }
        }
        return None;
    }

    pub fn find_map_widget_mut(&mut self) -> Option<&mut MapWidget> {
        let widget_count = self.stateful_widgets.len();
        if widget_count > 0 {
            let mut _offset = 0;
            for widget in self.stateful_widgets.iter_mut() {
                match widget {
                    StatefulWidgetType::Map(map_widget) => return Some(map_widget),
                    _ => {}
                }
                _offset += 1;
            }
        }
        return None;
    }
}

impl Draw for UI {
    fn draw_info(&mut self, frame: &mut ratatui::Frame<'_>) {
        self.render(None, Map(), frame);

        let credit_lines = build_credits();
        let credit_lines_length = credit_lines.len() as u16;
        let paragraph = Paragraph::new(credit_lines)
            .block(Block::default().borders(Borders::NONE))
            .style(Style::default().fg(Color::White).bg(Color::Black))
            .alignment(Alignment::Left)
            .wrap(Wrap { trim: true });

        let frame_size = frame.area();
        let paragraph_size = Rect::new(4, 4, frame_size.width - 4, credit_lines_length + 4);
        frame.render_widget(paragraph, paragraph_size);
    }

    fn draw_standard_widgets(&mut self, frame: &mut ratatui::Frame) {
        let widget_count = self.standard_widgets.len();
        if let Some(main_area) = self
            .ui_layout
            .as_ref()
            .unwrap()
            .get_ui_areas(LayoutType::StandardSplit)
            .get_area(UI_AREA_NAME_MAIN)
        {
            let area = main_area.area;
            let rect = area.to_rect();
            let max_width = area.width / 2;
            if widget_count > 0 {
                let mut _offset = 0;
                for widget in self.standard_widgets.iter_mut() {
                    match widget {
                        StandardWidgetType::LoadingScreen(loading_screen_widget) => {
                            frame.render_widget(loading_screen_widget.clone(), frame.area());
                        }
                        StandardWidgetType::StatLine(w) => {
                            frame.render_widget(
                                w.clone(),
                                Rect::new(rect.x + 1, rect.y, max_width, 1),
                            );
                        }
                        StandardWidgetType::UsageLine(w) => {
                            frame.render_widget(
                                w.clone(),
                                Rect::new(rect.x + 1, rect.height - 1, rect.width, 1),
                            );
                        }
                    }
                    _offset += 1;
                }
            }
        }
    }

    fn draw_loading_screen(&mut self, frame: &mut ratatui::Frame) {
        let widget_count = self.standard_widgets.len();
        if widget_count > 0 {
            for widget in self.standard_widgets.iter_mut() {
                match widget {
                    StandardWidgetType::LoadingScreen(loading_screen_widget) => {
                        frame.render_widget(loading_screen_widget.clone(), frame.area());
                    }
                    _ => {}
                }
            }
        }
    }

    fn draw_map_screen(&mut self, level: &mut Level, frame: &mut ratatui::Frame) {
        let widgets = self.stateful_widgets.iter_mut();
        for widget in widgets {
            match widget {
                StatefulWidgetType::Map(map_widget) => {
                    frame.render_stateful_widget(map_widget.clone(), frame.area(), level);
                }
                _ => {}
            }
        }
    }

    fn draw_console(&mut self, frame: &mut ratatui::Frame) {
        let widget_count = self.stateful_widgets.len();
        if widget_count > 0 {
            let ui_layout = self.ui_layout.as_mut().unwrap();
            let _ui_areas = ui_layout.get_or_build_areas(frame.area(), LayoutType::StandardSplit);
            for widget in self.stateful_widgets.iter_mut() {
                match widget {
                    // Render the container choice selection pop-up window
                    StatefulWidgetType::Console(console_input_state) => {
                        let console_area = self
                            .ui_layout
                            .as_ref()
                            .unwrap()
                            .get_ui_areas(LayoutType::StandardSplit)
                            .get_area(UI_AREA_NAME_CONSOLE)
                            .unwrap()
                            .area;

                        debug!("[ui] Rendering ContainerChoice widget");
                        frame.render_stateful_widget(
                            console_input_state.clone(),
                            console_area.to_rect(),
                            console_input_state,
                        );
                        // Stop here so we don't waste time drawing more widgets that will be hidden
                        return;
                    }
                    _ => {}
                }
            }
        }
    }

    fn draw_container_widgets(
        &mut self,
        widget_data: &mut WorldContainerWidgetData,
        frame: &mut ratatui::Frame,
    ) {
        let container_widget_data = &mut widget_data.container_widget_data;
        let widget_data_container_id = container_widget_data.container.get_self_item().get_id();
        let widget_count = self.stateful_widgets.len();
        if widget_count > 0 {
            let ui_layout = self.ui_layout.as_mut().unwrap();
            let _ui_areas = ui_layout.get_or_build_areas(frame.area(), LayoutType::StandardSplit);
            for widget in self.stateful_widgets.iter_mut() {
                match widget {
                    // Render the container choice selection pop-up window
                    StatefulWidgetType::ContainerChoice(container_choice_widget) => {
                        if let Some(ccd) = &mut widget_data.container_choice_data {
                            debug!("[ui] Rendering ContainerChoice widget");
                            frame.render_stateful_widget(
                                container_choice_widget.clone(),
                                frame.area(),
                                ccd,
                            );
                            // Stop here so we don't waste time drawing more widgets that will be hidden
                            return;
                        }
                    }
                    StatefulWidgetType::Container(container_widget) => {
                        // If the data belongs to this widget, render it
                        if container_widget.container_id == widget_data_container_id {
                            debug!("[ui] Rendering current ContainerWidget");
                            frame.render_stateful_widget(
                                container_widget.clone(),
                                frame.area(),
                                container_widget_data,
                            );
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    fn draw_character_info(
        &mut self,
        widget_data: &mut CharacterInfoWidgetData,
        frame: &mut ratatui::Frame,
    ) {
        let widget_count = self.stateful_widgets.len();
        if widget_count > 0 {
            let ui_layout = self.ui_layout.as_mut().unwrap();
            let _ui_areas = ui_layout.get_or_build_areas(frame.area(), LayoutType::StandardSplit);
            for widget in self.stateful_widgets.iter_mut() {
                match widget {
                    StatefulWidgetType::CharacterInfo(charcter_info_widget) => {
                        frame.render_stateful_widget(
                            charcter_info_widget.clone(),
                            frame.area(),
                            widget_data,
                        );
                    }
                    // Render the container choice selection pop-up window
                    StatefulWidgetType::ContainerChoice(container_choice_widget) => {
                        if let Some(ccd) =
                            &mut widget_data.current_containers_data.container_choice_data
                        {
                            debug!("[ui] Rendering ContainerChoice widget");
                            frame.render_stateful_widget(
                                container_choice_widget.clone(),
                                frame.area(),
                                ccd,
                            );
                        }
                    }
                    _ => {
                        continue;
                    }
                }
            }
        }
    }
}

fn build_credits() -> Vec<Line<'static>> {
    vec![
        Line::from(Span::raw("Made by Darren Joseph. Written in Rust.")),
        Line::from(Span::raw("--- Credits ---")),
        Line::from(Span::raw("Background music:")),
        Line::from(Span::raw(
            "Tavern Loop One by Alexander Nakarada | https://www.serpentsoundstudios.com",
        )),
        Line::from(Span::raw(
            "Music promoted by https://www.free-stock-music.com",
        )),
        Line::from(Span::raw("Attribution 4.0 International (CC BY 4.0)")),
        Line::from(Span::raw("https://creativecommons.org/licenses/by/4.0/")),
        Line::from(Span::raw("")),
        Line::from(Span::raw(
            "Celtic Ambiance by Alexander Nakarada (www.creatorchords.com)",
        )),
        Line::from(Span::raw(
            "Licensed under Creative Commons BY Attribution 4.0 License",
        )),
        Line::from(Span::raw("https://creativecommons.org/licenses/by/4.0/")),
    ]
}
