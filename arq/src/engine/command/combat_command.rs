use crate::ui::ui_layout::LayoutType;
use crate::map::position::Area;
use std::io;
use crate::engine::combat::CombatResult;
use ratatui::prelude::Widget;
use crate::character::battle::Battle;
use crate::engine::combat::CombatTurnChoiceEventType;
use crate::engine::command::command::Command;
use crate::engine::level::Level;
use crate::error::errors::ErrorWrapper;
use crate::terminal::terminal_manager::TerminalManager;
use crate::ui::ui::UI;
use crate::ui::ui::UIViewMode::Map;
use crate::ui::ui_areas::{BorderedArea, UI_AREA_NAME_MAIN};
use crate::widget::stateful::combat_widget::CombatWidget;
use crate::widget::StatefulWidgetType;

pub struct CombatCommand<'a, B: 'static + ratatui::backend::Backend> {
    pub level: &'a mut Level,
    pub ui: &'a mut UI,
    pub terminal_manager : &'a mut TerminalManager<B>,
    pub battle: Battle
}


impl <B: ratatui::backend::Backend> Command<()> for CombatCommand<'_, B> {
    async fn execute(&mut self) -> Result<(), ErrorWrapper> {
        let ui = &mut self.ui;
        ui.show_console();
        self.terminal_manager.clear_screen().expect("Screen should have been cleared");
        //verify_display_size::<B>(self.terminal_manager);

        let frame_area = Area::from_rect(self.terminal_manager.terminal.get_frame().size());

        let ui_layout= ui.ui_layout.as_mut().expect("Failed to get UI Layout");
        let ui_areas =ui_layout.get_or_build_areas(frame_area.to_rect(), LayoutType::CombatView);

        let main_area = ui_areas.get_area(UI_AREA_NAME_MAIN).unwrap().area;
        let _bordered_main_area = BorderedArea::from_area(main_area).unwrap();

        let combat_widget = CombatWidget {};
        ui.add_stateful_widget(StatefulWidgetType::Combat(combat_widget));

        // Input / Output loop
        while self.battle.in_progress {
            self.re_render().expect("Combat UI should have been drawn.");
        }
        return Ok(())
    }
}

impl <B: ratatui::backend::Backend> CombatCommand<'_, B> {
    pub fn new<'a>(ui: &'a mut UI, terminal_manager: &'a mut TerminalManager<B>, level: &'a mut Level, battle: Battle) -> CombatCommand<'a, B> {
        CombatCommand { level: level, ui, terminal_manager, battle }
    }

    fn re_render(&mut self) -> Result<(), io::Error> {
        let ui = &mut self.ui;
        let level = self.level.clone();
        self.terminal_manager.terminal.draw(|frame| {
            ui.render(Some(level), Map(), frame);
        })?;
        Ok(())
    }
}
