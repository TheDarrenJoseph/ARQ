use crate::engine::command::CommandState;
use crate::engine::command::command::{Command, CommandResult};
use crate::engine::command::util::CurrentContainersData;
use crate::engine::container_util;
use crate::engine::container_util::move_items;
use crate::engine::event::container::OpenedContainerEventData::TakeItems;
use crate::engine::event::container::OpenedContainerEventData::{
    MoveItemsToContainerChoiceSelection, OpenContainer,
};
use crate::engine::event::container::OpenedContainerEventType;
use crate::engine::event::container::{
    MoveItemsRequestV2, OpenedContainerEventData, PlayerInventoryContainer, SourceContainerScope,
    TargetContainerScope, WorldContainer, WorldContainerItemPosition,
};
use crate::engine::event::event::UIEventHandler;
use crate::engine::event::ui::AppEventType::OpenedContainerEvent;
use crate::engine::event::ui::TerminalEventHandler;
use crate::engine::event::ui::UIEvent;
use crate::engine::level::Level;
use crate::error::errors::{ErrorType, ErrorWrapper};
use crate::item_list_selection::ListSelection;
use crate::map::objects::container::Container;
use crate::map::objects::items::Item;
use crate::map::position::{Area, Position};
use crate::terminal::terminal_manager::TerminalManager;
use crate::ui::bindings::input_bindings::KeyBindings;
use crate::ui::bindings::open_bindings::{OpenInput, OpenKeyBindings, map_open_input_to_side};
use crate::ui::ui::UIViewMode::Map;
use crate::ui::ui::{UI, UIViewMode};
use crate::ui::ui_areas::{UI_AREA_NAME_MAIN, UIArea};
use crate::ui::ui_layout::LayoutType;
use crate::widget::standard::usage_line::UsageCommand;
use crate::widget::stateful::container_choice_widget::build_container_choice_widget_data;
use crate::widget::stateful::container_choice_widget::{ContainerChoice, ContainerChoiceWidget};
use crate::widget::stateful::container_widget::{
    ContainerWidget, ContainerWidgetData, WorldContainerWidgetData,
};
use crate::widget::{StandardWidgetType, StatefulWidgetType};
use crossterm::event::KeyCode;
use log::{debug, error, info};
use ratatui::backend::Backend;
use tokio::sync::mpsc;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

pub struct OpenCommand {
    pub key_bindings: OpenKeyBindings,
    pub containers_data: CurrentContainersData,
}

pub struct OpenCommandChannels {
    pub container_event_receiver: UnboundedReceiver<UIEvent>, // This receives events from all the container widgets/their data handling
    pub child_container_sender: UnboundedSender<UIEvent>, // This is the sender channel that all child containers / their data that get opened will use
}

const UI_USAGE_HINT: &str = "Up/Down - Move\nEnter/q - Toggle/clear selection\nEsc - Exit";
const NOTHING_ERROR: &str = "There's nothing here to open.";

// These are the default usage commands available when opening a container on the map that isn't the Player's inventory
fn world_container_default_usage_commands() -> Vec<UsageCommand> {
    vec![
        UsageCommand::for_container_event(
            KeyCode::Char('o'),
            String::from("open"),
            OpenedContainerEventType::OpenContainer,
        ),
        UsageCommand::for_container_event(
            KeyCode::Char('m'),
            String::from("move"),
            OpenedContainerEventType::MoveItems,
        ),
        UsageCommand::for_container_event(
            KeyCode::Char('c'),
            String::from("move-to-container"),
            OpenedContainerEventType::ShowMoveContainerChoices,
        ),
        UsageCommand::for_container_event(
            KeyCode::Char('t'),
            String::from("take"),
            OpenedContainerEventType::TakeItems,
        ),
        UsageCommand::for_container_event(
            KeyCode::Esc,
            String::from("close"),
            OpenedContainerEventType::Close,
        ),
    ]
}

impl<B: ratatui::backend::Backend + 'static> Command<(), B> for OpenCommand {
    async fn execute(
        &mut self,
        mut state: CommandState<'_, B>,
    ) -> Result<CommandResult<()>, ErrorWrapper> {
        // Use the existing map UI and update the console prompt to ask what to open
        let input_result = self.prompt(
            "What do you want to open?. Arrow keys to choose. Repeat usage to choose current location.".to_string(),
            &mut state
        ).await?;

        if let Some(input) = input_result {
            let side = map_open_input_to_side(input);
            if side.is_some() {
                let level = state.levels.get_level();
                if let Some(p) = level.find_adjacent_player_position(side) {
                    return Ok(CommandResult::for_done(
                        self.open_container_at_pos(p, &mut state).await?,
                    ));
                }
            } else {
                let level = state.levels.get_level();
                // Current position
                let player_pos = level.get_player_position();
                if let Some(p) = player_pos {
                    return Ok(CommandResult::for_done(
                        self.open_container_at_pos(p, &mut state).await?,
                    ));
                }
            }
        }

        return ErrorWrapper::internal_result(NOTHING_ERROR.to_string());
    }
}

impl OpenCommand {
    fn re_render<B: Backend>(
        &mut self,
        state: &mut CommandState<'_, B>,
    ) -> Result<(), ErrorWrapper> {
        let ui = &mut state.ui_wrapper.ui;
        let level = state.levels.get_level().clone();
        let _ = state.ui_wrapper.terminal_manager.draw(|frame| {
            ui.render(Some(level), Map(), frame);
        });
        Ok(())
    }

    async fn prompt<B: Backend>(
        &mut self,
        prompt_text: String,
        state: &mut CommandState<'_, B>,
    ) -> Result<Option<OpenInput>, ErrorWrapper> {
        state.ui_wrapper.ui.set_console_buffer(prompt_text);
        self.re_render(state)?;

        let key = state
            .ui_wrapper
            .terminal_event_handler
            .next_key()
            .await
            .expect("Should return Key input");

        Ok(self.key_bindings.get_input(key).cloned())
    }

    fn find_container<B: Backend>(
        &mut self,
        position: Position,
        state: &mut CommandState<'_, B>,
    ) -> Option<Container> {
        if let Some(map) = &mut state.levels.get_level_mut().map {
            if let Some(c) = map.containers.get(&position) {
                let item_count = c.get_top_level_count();
                if item_count > 0 {
                    log::info!("Found map container.");

                    // Automatically open any fixed container if it's the only item in this area container
                    // For example, a single Chest in the Floor container
                    let contains_single_container =
                        item_count == 1 && c.get_contents()[0].is_fixed_container();
                    if contains_single_container && c.get_contents()[0].get_top_level_count() > 0 {
                        return Some(c.get_contents()[0].clone());
                    } else {
                        // Otherwise, show everything in this area container
                        return Some(c.clone());
                    }
                }
            }
        }
        None
    }

    // Updates the UI usage line widget to reflect an opened container
    fn update_usage_line<B: Backend>(&mut self, state: &mut CommandState<'_, B>) {
        for widget in state.ui_wrapper.ui.get_standard_widgets_mut().iter_mut() {
            match widget {
                StandardWidgetType::UsageLine(usage_line_widget) => {
                    usage_line_widget.commands = world_container_default_usage_commands();
                }
                _ => {}
            }
        }
    }

    fn reset_usage_line<B: Backend>(&mut self, state: &mut CommandState<'_, B>) {
        for widget in state.ui_wrapper.ui.get_standard_widgets_mut().iter_mut() {
            match widget {
                StandardWidgetType::UsageLine(usage_line_widget) => {
                    usage_line_widget.reset_commands();
                }
                _ => {}
            }
        }
    }

    // This sets up everything needed to open containers, we set:
    // The initial event handling state (which tracks the containers being opened, and their widget data)
    // The initial container widget is sent to the UI
    // UI console and command hints are updated
    async fn open_container_bootstrapping<B: Backend>(
        &mut self,
        c: &Container,
        state: &mut CommandState<'_, B>,
    ) -> OpenCommandChannels {
        state
            .ui_wrapper
            .ui
            .set_console_buffer(UI_USAGE_HINT.to_string());

        let frame_size = state
            .ui_wrapper
            .terminal_manager
            .terminal
            .get_frame()
            .area();
        let mut ui_layout = state.ui_wrapper.ui.ui_layout.clone().unwrap();
        let ui_areas = ui_layout.get_or_build_areas(frame_size, LayoutType::StandardSplit);

        // This is a special channel designed to allow widget data to send events back to this command
        // So that we can properly perform actions like closing the container display, opening a child container or taking items
        let (container_event_sender, container_event_receiver) =
            mpsc::unbounded_channel::<UIEvent>();
        // This is the sender channel that all child containers that get opened will use
        let child_container_sender = container_event_sender.clone();

        let container_id = c.get_self_item().get_id();
        let main_area = ui_areas.get_area(UI_AREA_NAME_MAIN).unwrap();
        // Properly calculate the inner window pane area for the left-hand container widget
        let ui_area = container_pane_ui_area(main_area.clone());

        // Total area height - 3 for title, heading, and stat line
        let line_count = main_area.area.height - 3;
        let widget_data = ContainerWidgetData::new(
            c.clone(),
            Some(ui_area),
            line_count as i32,
            world_container_default_usage_commands(),
            container_event_sender.clone(),
        );

        self.containers_data
            .add_container_data(container_id, widget_data.clone());
        self.update_usage_line(state);

        // Add the container widget to the UI
        let container_widget =
            ContainerWidget::new(self.containers_data.current_container_id.unwrap());
        state
            .ui_wrapper
            .ui
            .add_stateful_widget(StatefulWidgetType::Container(container_widget));

        OpenCommandChannels {
            container_event_receiver,
            child_container_sender,
        }
    }

    async fn open_container_at_pos<B: Backend>(
        &mut self,
        position: Position,
        state: &mut CommandState<'_, B>,
    ) -> Result<(), ErrorWrapper> {
        self.re_render(state)?;

        let to_open: Option<Container> = self.find_container(position, state);
        if let Some(c) = to_open {
            // Once we have a container, we can open it
            // (start rendering the required container widgets for interacting with it)
            state.ui_wrapper.ui.clear_console_buffer();
            // self.re_render()?;
            log::info!(
                "Player opening container of type {:?} and length: {} at map position: [{}, {}]",
                c.container_type,
                c.get_total_count(),
                &position.x,
                &position.y
            );
            return self.open_container(position.clone(), &c, state).await;
        } else {
            let _ = self.prompt("There's nothing to open there".to_string(), state);
            return ErrorWrapper::internal_result(NOTHING_ERROR.to_string());
        }
    }

    // Opens the container specified by the position and container args
    async fn open_container<B: Backend>(
        &mut self,
        position: Position,
        container: &Container,
        state: &mut CommandState<'_, B>,
    ) -> Result<(), ErrorWrapper> {
        log::info!(
            "Player opening container: {} at position: {:?}",
            container.get_self_item().get_name(),
            position
        );

        let channels = self.open_container_bootstrapping(container, state).await;
        let mut container_event_receiver = channels.container_event_receiver;
        let child_container_sender = channels.child_container_sender;

        let terminal_manager = &mut state.ui_wrapper.terminal_manager;
        let ui = &mut state.ui_wrapper.ui;

        let mut running = true;
        while running {
            let current_container_id = self.containers_data.current_container_id.unwrap();

            let current_container_widget_data = self
                .containers_data
                .widget_data_by_id
                .get_mut(&current_container_id)
                .unwrap();

            let world_container_widget_data = WorldContainerWidgetData {
                container_widget_data: current_container_widget_data.clone(),
                container_choice_data: self.containers_data.container_choice_data.clone(),
            };

            let _ = terminal_manager.draw(|frame| {
                ui.render(
                    None,
                    UIViewMode::Container(world_container_widget_data),
                    frame,
                );
            });

            // Whenever there's a UI event, ask the widget data to handle it
            debug!("[open_command] Waiting for a UI event");

            if let Some(e) = state
                .ui_wrapper
                .terminal_event_handler
                .receiver
                .recv()
                .await
            {
                // If we have a container choice data set, it takes priority
                // Handle any events specific to choosing a container
                let choice_event = e.clone();
                if let Some(choice_data) = &mut self.containers_data.container_choice_data {
                    debug!(
                        "[open_command] Delegating Container Choice UI Event (container choice)"
                    );
                    choice_data.handle_event(choice_event).await;
                } else {
                    debug!("[open_command] Delegating Current Container UI Event (container)");
                    current_container_widget_data.handle_event(e).await;
                }
            } else {
                info!("[open_command] Receiver returned None!");
                running = false;
            }

            // If the widget data has sent us an event, handle that
            match container_event_receiver.try_recv() {
                Ok(event) => {
                    error!("[open_command] Handling event: {:?}", event.name());
                    // Handle the event / break the loop if we need to
                    running = handle_container_event(
                        terminal_manager,
                        ui,
                        state.levels.get_level_mut(),
                        position.clone(),
                        event,
                        &mut state.ui_wrapper.terminal_event_handler,
                        &mut self.containers_data,
                        child_container_sender.clone(),
                    )
                    .await;
                }
                Err(e) => {
                    error!("[open_command] Could not receive container event: {:?}", e);
                }
            }
        }

        self.reset_usage_line(state);
        Ok(())
    }
}

async fn handle_container_event<'a, B: ratatui::backend::Backend>(
    terminal_manager: &mut TerminalManager<B>, // Necessary for building new widgets / widget data
    ui: &'a mut UI,                            // Necessary for building new widgets / widget data
    level: &'a mut Level, // Necessary to make actual changes to the level / world
    position: Position,   // Needed for TakeItems
    event: UIEvent,
    event_handler: &mut TerminalEventHandler, // This provides terminal IO input (key input)
    containers_data: &mut CurrentContainersData, // Tracks the currently open containers / relevant widget data
    child_container_sender: UnboundedSender<UIEvent>,
) -> bool {
    let frame_size = terminal_manager.terminal.get_frame().area();
    let mut ui_layout = ui.ui_layout.clone().unwrap();
    let ui_areas = ui_layout.get_or_build_areas(frame_size, LayoutType::StandardSplit);

    let current_container_id = containers_data.current_container_id.unwrap().clone();
    let widget_data_by_id = &mut containers_data.widget_data_by_id;
    let container_ids = &mut containers_data.container_ids;

    let container_choice_data = &mut containers_data.container_choice_data;

    // If we have a container choice data set, it takes priority
    // Handle any events specific to choosing a container
    if let Some(_choice_data) = container_choice_data {
        log::info!("Handling events for existing ContainerChoiceWidgetData");
        match event {
            // Clear the data if we're exiting the widget
            UIEvent::AppEvent(OpenedContainerEvent(OpenedContainerEventType::Close, None)) => {
                log::info!("Handling Close event");
                containers_data.container_choice_data = None;
            }
            // This handles the container choice within the container choice widget
            // attempting to actually move the selected items  from the current container
            // to the chosen container choice (target from the choice selection event)
            UIEvent::AppEvent(OpenedContainerEvent(
                OpenedContainerEventType::MoveToContainerChoiceSelection,
                Some(MoveItemsToContainerChoiceSelection(target)),
            )) => {
                log::info!("Handling MoveItemsToContainerChoiceSelection event");

                // Grab all the items selected in the current container widget (before the container choice was presented)
                let current_container_widget_data: ContainerWidgetData = widget_data_by_id
                    .get(&current_container_id)
                    .unwrap()
                    .clone();

                // Build a move items request containing everything currently selected
                let source_container = current_container_widget_data.container.clone();
                let items_selected = current_container_widget_data
                    .item_list_selection
                    .get_selected_items();
                let mut to_move: Vec<Item> = Vec::new();
                items_selected
                    .iter()
                    .for_each(|item| to_move.push(item.clone()));
                let data = MoveItemsRequestV2 {
                    source: SourceContainerScope::WorldContainer(WorldContainer {
                        container: source_container.clone(),
                        position: position.clone(),
                    }),
                    target: target,
                    to_move: to_move,
                };

                // Try to move all the items selected into the container choice
                let result = move_items(data, level);
                match result {
                    Ok(response) => {
                        ui.set_console_buffer(response.message.clone());
                        event_handler
                            .sender
                            .send(UIEvent::AppEvent(OpenedContainerEvent(
                                OpenedContainerEventType::MoveToContainerChoiceResult,
                                Some(OpenedContainerEventData::MoveItemsToContainerChoiceResult(
                                    response,
                                )),
                            )))
                            .unwrap();
                    }
                    Err(error_wrapper) => match error_wrapper.error_type {
                        ErrorType::DISPLAYABLE => {
                            ui.set_console_buffer(error_wrapper.displayable_message.unwrap());
                        }
                        _ => {
                            error!(
                                "Error while moving items to another container: {:?}",
                                error_wrapper
                            );
                        }
                    },
                }
                containers_data.container_choice_data = None;
            }
            _ => {}
        }
    } else {
        // Handle any other events for within a container
        match event {
            UIEvent::AppEvent(OpenedContainerEvent(OpenedContainerEventType::Close, None)) => {
                let closing_container_id = current_container_id.clone();
                if widget_data_by_id.len() > 1 {
                    // If we have more than one container opened, remove the current one
                    let stateful_widgets = ui.get_stateful_widgets_mut();
                    let current_widget_index = stateful_widgets.iter().position(|widget| {
                        return match widget {
                            StatefulWidgetType::Container(container_widget) => {
                                container_widget.container_id == closing_container_id
                            }
                            _ => false,
                        };
                    });
                    if let Some(idx) = current_widget_index {
                        // The index of the parent container
                        let parent_container_id =
                            container_ids.get(container_ids.len() - 2).unwrap();

                        // Update the parent container with the updated current container contents
                        let current_widget_data = widget_data_by_id
                            .get(&current_container_id)
                            .unwrap()
                            .clone();
                        let parent_container_widget_data =
                            widget_data_by_id.get_mut(parent_container_id).unwrap();
                        let updated_container = current_widget_data.container.clone();
                        parent_container_widget_data
                            .container
                            .replace_container(updated_container);

                        // Remove the widget and it's data
                        stateful_widgets.remove(idx);
                        widget_data_by_id.remove(&current_container_id);

                        // Drop the last container id from the list
                        container_ids.pop();
                        // Set the current container ID to the last one in the list
                        containers_data.current_container_id =
                            Some(container_ids.last().unwrap().clone());
                    }
                } else if widget_data_by_id.len() == 1 {
                    // If only one container is open, stop the command
                    return false;
                }
            }
            UIEvent::AppEvent(OpenedContainerEvent(
                OpenedContainerEventType::OpenContainer,
                Some(OpenContainer(open_container_request)),
            )) => {
                let target_container = open_container_request.target;
                let target_container_id = target_container.get_self_item().get_id();
                let container_widget = ContainerWidget::new(target_container_id);

                ui.add_stateful_widget(StatefulWidgetType::Container(container_widget));

                let main_area = ui_areas.get_area(UI_AREA_NAME_MAIN).unwrap();
                // Properly calculate the inner window pane area for the left-hand container widget
                let ui_area = container_pane_ui_area(main_area.clone());

                // Total area height - 3 for title, heading, and stat line
                let line_count = main_area.area.height - 3;
                let container_widget_data = ContainerWidgetData::new(
                    target_container,
                    Some(ui_area),
                    line_count as i32,
                    world_container_default_usage_commands(),
                    child_container_sender.clone(),
                );

                widget_data_by_id.insert(target_container_id, container_widget_data);
                container_ids.push(target_container_id);
                containers_data.current_container_id = Some(target_container_id);
            }
            UIEvent::AppEvent(OpenedContainerEvent(
                OpenedContainerEventType::TakeItems,
                Some(TakeItems(mut data)),
            )) => {
                log::info!(
                    "[open usage] Received data for TakeItems with {} items",
                    data.to_take.len()
                );
                data.position = Some(position.clone());

                let result = container_util::player_take_items(data, level);
                match result {
                    // If we have a result for this take handling, send it back via the main event handler
                    // So that the container widget/data can update appropriately
                    Ok(take_items_response) => {
                        ui.set_console_buffer(take_items_response.message.clone());
                        event_handler
                            .sender
                            .send(UIEvent::AppEvent(OpenedContainerEvent(
                                OpenedContainerEventType::TakeItemsResult,
                                Some(OpenedContainerEventData::TakeItemsResult(
                                    take_items_response,
                                )),
                            )))
                            .unwrap();
                    }
                    Err(error_wrapper) => match error_wrapper.error_type {
                        ErrorType::DISPLAYABLE => {
                            ui.set_console_buffer(error_wrapper.displayable_message.unwrap());
                        }
                        _ => {
                            error!("Error while taking items: {:?}", error_wrapper);
                        }
                    },
                }
            }
            UIEvent::AppEvent(OpenedContainerEvent(
                OpenedContainerEventType::MoveItems,
                Some(OpenedContainerEventData::MoveItemsWithinSource(data)),
            )) => {
                // The position passed into the event handling will be the position of the container we opened
                let opened_container_position = position.clone();

                // We're either moving items into a container inside the current world container, or to a specific item position
                let data = if let Some(target_container) = data.target_container {
                    MoveItemsRequestV2 {
                        source: SourceContainerScope::WorldContainer(WorldContainer {
                            container: data.source_container.clone(),
                            position: opened_container_position,
                        }),
                        target: TargetContainerScope::WorldContainer(WorldContainer {
                            container: target_container.clone(),
                            position: opened_container_position,
                        }),
                        to_move: data.to_move.clone(),
                    }
                } else {
                    let target_position_item = data.target_position_item.unwrap();
                    MoveItemsRequestV2 {
                        source: SourceContainerScope::WorldContainer(WorldContainer {
                            container: data.source_container.clone(),
                            position: opened_container_position,
                        }),
                        target: TargetContainerScope::WorldContainerItemPosition(
                            WorldContainerItemPosition {
                                target_position_item: target_position_item.clone(),
                                position: opened_container_position,
                            },
                        ),
                        to_move: data.to_move.clone(),
                    }
                };

                let result = container_util::move_items(data, level);
                match result {
                    Ok(response) => {
                        info!("[open_command] Move items success, sending result event");
                        ui.set_console_buffer(response.message.clone());
                        event_handler
                            .sender
                            .send(UIEvent::AppEvent(OpenedContainerEvent(
                                OpenedContainerEventType::MoveItemsResult,
                                Some(OpenedContainerEventData::MoveItemsWithSourceResult(
                                    response,
                                )),
                            )))
                            .unwrap();
                    }
                    Err(error_wrapper) => {
                        info!("[open_command] Move items failure");
                        match error_wrapper.error_type {
                            ErrorType::DISPLAYABLE => {
                                ui.set_console_buffer(error_wrapper.displayable_message.unwrap());
                            }
                            _ => {
                                error!("Error while moving items: {:?}", error_wrapper);
                            }
                        }
                    }
                }
            }
            UIEvent::AppEvent(OpenedContainerEvent(
                OpenedContainerEventType::ShowMoveContainerChoices,
                Some(OpenedContainerEventData::MoveItemsToContainerChoice(data)),
            )) => {
                info!("[open_command::handle_container_event] handling MoveItemsToContainerChoice");
                let container_choice_widget = ContainerChoiceWidget::new();
                // Register the widget with the UI
                ui.add_stateful_widget(StatefulWidgetType::ContainerChoice(
                    container_choice_widget,
                ));

                let player_mut = level.characters.get_player_mut();
                if let Some(player) = player_mut {
                    let player_position = player.get_global_position().clone();
                    let inventory = player.get_inventory();

                    // Step 1 - Build container choices from the source container
                    let container_choices = container_util::build_container_choices(
                        &data.source,
                        TargetContainerScope::PlayerInventory(PlayerInventoryContainer {
                            container: inventory.clone(),
                        }),
                        player_position,
                    );
                    let mut choices = container_choices.unwrap();

                    let player_pos = player.get_global_position();

                    // Step 2 - Add additional container choices from nearby
                    // Check the player's current position and neighbors
                    // for any containers we might want to move items to
                    if let Some(map) = &level.map {
                        let level_containers = &map.containers;
                        for nearby_pos in player_pos.get_neighbors() {
                            if let Some(ncc) = level_containers.get(&nearby_pos) {
                                let neighbor_container_name =
                                    ncc.get_self_item().get_name().clone();

                                choices.push(ContainerChoice {
                                    container_scope: TargetContainerScope::WorldContainer(
                                        WorldContainer {
                                            container: ncc.clone(),
                                            position: nearby_pos.clone(),
                                        },
                                    ),
                                    location_name: format!(
                                        "{} ({})",
                                        neighbor_container_name,
                                        player_pos.describe_neighbor(nearby_pos)
                                    ),
                                });

                                let child_containers: Vec<Container> = if ncc.is_true_container() {
                                    ncc.get_contents()
                                        .iter()
                                        .filter(|c| c.is_true_container())
                                        .cloned()
                                        .collect()
                                } else {
                                    Vec::new()
                                };
                                for child_container in child_containers {
                                    let child_container_name =
                                        ncc.get_self_item().get_name().clone();
                                    choices.push(ContainerChoice {
                                        container_scope: TargetContainerScope::WorldContainer(
                                            WorldContainer {
                                                container: child_container.clone(),
                                                position: nearby_pos.clone(),
                                            },
                                        ),
                                        location_name: format!(
                                            "{} ({})",
                                            child_container_name, neighbor_container_name
                                        ),
                                    })
                                }
                            }
                        }
                    }

                    info!(
                        "[open_command::handle_container_event] building ContainerChoiceWidgetData"
                    );
                    let container_choice_data = build_container_choice_widget_data(
                        choices,
                        ui_areas.clone(),
                        child_container_sender,
                    );
                    containers_data.container_choice_data = Some(container_choice_data);
                }
            }
            _ => {}
        }
    }

    // Keep running by default
    true
}

fn container_pane_ui_area(main_area: UIArea) -> Area {
    Area::new(
        Position::new(
            // + 1 to avoid the outer window border
            main_area.area.start_position.x + 1,
            // +1 to avoid the stat bar
            main_area.area.start_position.y + 1,
        ),
        // -2 for outer window borders
        main_area.area.width - 2,
        // -1 to account for the stat bar
        main_area.area.height - 1,
    )
}
