use crate::character::Character;
use crate::character::equipment::Equipment;
use crate::engine::command::util::CurrentContainersData;
use crate::engine::event::container::{
    OpenedContainerEventData, OpenedContainerEventType, SourceContainerScope, TargetContainerScope,
};
use crate::engine::event::event::UIEventHandler;
use crate::engine::event::ui::AppEventType::OpenedContainerEvent;
use crate::engine::event::ui::UIEvent;
use crate::item_list_selection::ItemListSelection;
use crate::map::objects::container::Container;
use crate::ui::ui_areas::{UI_AREA_NAME_MAIN, UIAreas};
use crate::widget::stateful::character_details_widget::{
    CharacterDetailsWidget, CharacterDetailsWidgetData, ViewMode,
};
use crate::widget::stateful::container_widget::ContainerWidget;
use crate::widget::stateful::equipment_widget::EquipmentWidget;
use crate::widget::stateful::equipment_widget::EquipmentWidgetData;
use crossterm::event::{Event, KeyCode};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::prelude::{Color, Line, Modifier, StatefulWidget, Style};
use ratatui::symbols::line::VERTICAL;
use ratatui::widgets::{Block, Borders, Tabs, Widget};
use tokio::sync::mpsc;
use tokio::sync::mpsc::UnboundedSender;
use uuid::Uuid;

#[derive(PartialEq, Clone, Debug)]
pub enum TabChoice {
    INVENTORY,
    EQUIPMENT,
    CHARACTER,
}

#[derive(Clone)]
pub struct Tab {
    tab_choice: TabChoice,
    title: String,
}

impl Tab {
    // Returns the 1st tab
    pub fn first() -> Tab {
        Tab {
            tab_choice: TabChoice::INVENTORY,
            title: String::from("Inventory"),
        }
    }

    // Returns all possible tabs in order
    pub fn values() -> Vec<Tab> {
        let inventory_tab = Tab {
            tab_choice: TabChoice::INVENTORY,
            title: String::from("Inventory"),
        };
        let equipment_tab = Tab {
            tab_choice: TabChoice::EQUIPMENT,
            title: String::from("Equipment"),
        };
        let character_tab = Tab {
            tab_choice: TabChoice::CHARACTER,
            title: String::from("Character"),
        };
        vec![inventory_tab, equipment_tab, character_tab]
    }
}

#[derive(Debug, Clone)]
pub struct CharacterInfoWidget {
    pub container_widget: ContainerWidget,
    pub equipment_widget: EquipmentWidget,
    pub character_details_widget: CharacterDetailsWidget,
}

impl CharacterInfoWidget {
    pub fn new(inventory_container_id: Uuid) -> CharacterInfoWidget {
        let container_widget = ContainerWidget::new(inventory_container_id);
        let equipment_widget = EquipmentWidget::new();
        let character_details_widget = CharacterDetailsWidget::new();
        CharacterInfoWidget {
            container_widget,
            equipment_widget,
            character_details_widget,
        }
    }

    fn build_tabs(&self, current_tab_choice: i32) -> Tabs<'_> {
        // All tab values
        let tabs = Tab::values();
        let tab_titles: Vec<_> = tabs
            .iter()
            .map(|t| t.title.clone())
            .map(Line::from)
            .collect();
        let tabs = Tabs::new(tab_titles)
            .block(Block::default().borders(Borders::NONE))
            .style(Style::default().bg(Color::Black).fg(Color::White))
            .highlight_style(Style::default().add_modifier(Modifier::REVERSED))
            .divider(VERTICAL)
            .select(current_tab_choice as usize);
        return tabs;
    }
}

#[derive(Debug, Clone)]
pub struct CharacterInfoWidgetData {
    pub tab_choice: TabChoice,
    pub inventory_container: Container,
    pub ui_areas: UIAreas,
    pub event_sender: mpsc::UnboundedSender<UIEvent>,
    pub current_containers_data: CurrentContainersData, // Tracks the currently open containers / relevant widget data
    pub equipment_widget_data: EquipmentWidgetData,
    pub character_details_widget_data: CharacterDetailsWidgetData,
}

impl CharacterInfoWidgetData {
    pub fn new(
        inventory_container: Container,
        player_character: Character,
        equipment: Equipment,
        ui_areas: UIAreas,
        container_event_sender: UnboundedSender<UIEvent>,
    ) -> CharacterInfoWidgetData {
        let items = inventory_container.to_cloned_item_list();

        // Total area height - 4 for:
        // title, heading, and stat line
        // Plus the tabs for each section of the character info view
        let main_area = ui_areas.get_area(UI_AREA_NAME_MAIN).unwrap();
        let line_count = main_area.area.height - 4;
        let _item_list_selection = ItemListSelection::new(items.clone(), line_count.into());

        CharacterInfoWidgetData {
            tab_choice: TabChoice::INVENTORY,
            inventory_container: inventory_container.clone(),
            ui_areas: ui_areas.clone(),
            event_sender: container_event_sender.clone(),
            current_containers_data: CurrentContainersData::new(),
            equipment_widget_data: EquipmentWidgetData::new(main_area.clone(), equipment),
            character_details_widget_data: CharacterDetailsWidgetData::new(
                main_area.clone(),
                player_character,
                ViewMode::VIEW,
            ),
        }
    }
}

impl UIEventHandler for CharacterInfoWidgetData {
    async fn handle_event(&mut self, event: UIEvent) {
        log::debug!("[container_info_widget] Handling event: {:?}", event.name());

        match event.clone() {
            // Changing tabs
            UIEvent::Terminal(terminal_event) => {
                match terminal_event {
                    Event::Key(ke) => {
                        match ke.code {
                            // These are key specific as they are not attached to events and thus are purely UI controls for the widget
                            // These may move into some bindings in future to make them dynamic instead of hardcoded
                            KeyCode::Right => {
                                let tab_choices = Tab::values();
                                let tab_index = tab_choices
                                    .iter()
                                    .position(|t| t.tab_choice == self.tab_choice)
                                    .unwrap();

                                if tab_index < tab_choices.len() - 1 {
                                    self.tab_choice =
                                        tab_choices.get(tab_index + 1).unwrap().tab_choice.clone();
                                } else {
                                    // Wrap around to the start again
                                    self.tab_choice =
                                        tab_choices.get(0).unwrap().tab_choice.clone();
                                }
                            }
                            _ => {}
                        }
                    }
                    _ => {
                        // no-op
                    }
                }
            }
            // Moving items between different containers
            UIEvent::AppEvent(OpenedContainerEvent(
                OpenedContainerEventType::MoveToContainerChoiceResult,
                Some(OpenedContainerEventData::MoveItemsToContainerChoiceResult(ref response)),
            )) => {
                // If the target is in the current containers data (in Inventory) then make sure to handle it here first
                match &response.request.target {
                    TargetContainerScope::PlayerInventory(pic_target) => {
                        let target_container_id = pic_target.container.get_self_item().get_id();
                        if let Some(target_data) = self
                            .current_containers_data
                            .get_data_mut(target_container_id)
                        {
                            let target_event = event.clone();
                            target_data.handle_event(target_event).await;
                        }
                    }
                    _ => {}
                }

                match &response.request.source {
                    SourceContainerScope::PlayerInventory(pic_source) => {
                        let target_container_id = pic_source.container.get_self_item().get_id();
                        if let Some(target_data) = self
                            .current_containers_data
                            .get_data_mut(target_container_id)
                        {
                            let target_event = event.clone();
                            target_data.handle_event(target_event).await;
                        }
                    }
                    _ => {}
                }

                // We're done if we've handled both target and source
                return;
            }
            _ => {}
        }

        if let Some(current_container_data) = self.current_containers_data.get_current_data_mut() {
            current_container_data.handle_event(event).await;
        }
    }
}

impl StatefulWidget for CharacterInfoWidget {
    type State = CharacterInfoWidgetData;

    fn render(self, _area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        // This is the main window area, which is the window above the console on the standard split window
        let main_area_bordered = state.ui_areas.get_bordered_area(UI_AREA_NAME_MAIN);

        let widget_data = state;

        let heading_area = Rect::new(
            main_area_bordered.inner.start_position.x,
            main_area_bordered.inner.start_position.y,
            main_area_bordered.inner.width,
            1,
        );

        let current_tab_choice = widget_data.tab_choice.clone() as i32;
        let tabs = self.build_tabs(current_tab_choice);
        tabs.render(heading_area, buf);

        let tab_window_area_inner = Rect::new(
            main_area_bordered.inner.start_position.x,
            // + 1 to the inner area start to avoid the Character Info tabs
            main_area_bordered.inner.start_position.y + 1,
            main_area_bordered.inner.width,
            // - 1 to height to account for the tabs
            main_area_bordered.inner.height - 1,
        );
        match widget_data.tab_choice {
            TabChoice::INVENTORY => {
                if let Some(current_container_data) =
                    widget_data.current_containers_data.get_current_data_mut()
                {
                    self.container_widget.render(
                        tab_window_area_inner,
                        buf,
                        current_container_data,
                    );
                }
            }
            TabChoice::EQUIPMENT => {
                self.equipment_widget.render(
                    tab_window_area_inner,
                    buf,
                    &mut widget_data.equipment_widget_data,
                );
            }
            TabChoice::CHARACTER => {
                self.character_details_widget.render(
                    tab_window_area_inner,
                    buf,
                    &mut widget_data.character_details_widget_data,
                );
            }
        }
    }
}
