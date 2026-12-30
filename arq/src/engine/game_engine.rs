use crate::combat::CombatData;
use crate::widget::StatefulWidgetType::Combat;
use crate::character::builder::character_builder::{
    CharacterBuilder, CharacterPattern, build_dev_player_inventory,
};
use crate::character::characters::Characters;
use crate::engine::TurnOutcome;
use crate::engine::TurnOutcome::{ExitToMenu, Nothing};
use crate::engine::command::character_info::CharacterInfoCommand;
use crate::engine::command::command::{Command, CommandIntent, CommandResult};
use crate::engine::command::dialog_command::DialogCommand;
use crate::engine::command::game_over_command::GameOverChoicesCommand;
use crate::engine::command::generate_map::GenerateMapCommand;
use crate::engine::command::look_command::LookCommand;
use crate::engine::command::menu_command::{MenuCommand, MenuSideEffect};
use crate::engine::command::open_command::OpenCommand;
use crate::engine::command::util::CurrentContainersData;
use crate::engine::command::{CommandContext, CommandState};
use crate::engine::engine_helpers::game_loop::game_loop;
use crate::engine::engine_helpers::input_handler::InputHandler;
use crate::engine::engine_helpers::spawning::{respawn_npcs, respawn_player};
use crate::engine::event::ui::TerminalEventHandler;
use crate::engine::level::{LevelChange, LevelChangeResult, Levels, init_level_manager};
use crate::error::errors::ErrorWrapper;
use crate::map::Map;
use crate::map::position::{Area, Side};
use crate::menu;
use crate::settings::{
    SETTING_BG_MUSIC, SETTING_RESOLUTION, SETTING_RNG_SEED, Settings, build_settings,
};
use crate::sound::sound::{SoundSinks, build_sound_sinks};
use crate::terminal::terminal_manager::TerminalManager;
use crate::ui::bindings::action_bindings::PlayerAction;
use crate::ui::resolution::Resolution;
use crate::ui::ui::{MenuChoice, build_ui};
use crate::ui::ui_areas::UI_AREA_NAME_CONSOLE;
use crate::ui::ui_layout::LayoutType;
use crate::ui::ui_wrapper::UIWrapper;
use crate::widget::standard::character_stat_line::CharacterStatLineWidget;
use crate::widget::standard::usage_line::UsageLineWidget;
use crate::widget::stateful::console_input_widget::ConsoleInputState;
use crate::widget::{StandardWidgetType, StatefulWidgetType};
use crossterm::event::KeyCode;
use log::info;
use rand_seeder::Seeder;
use ratatui::backend::Backend;
use std::io::{Error, ErrorKind};
use crate::engine::command::combat_command::CombatCommand;

pub struct GameEngine<B: 'static + Backend> {
    pub ui_wrapper: UIWrapper<B>,
    pub(crate) settings: Settings,
    pub levels: Levels,
    sound_sinks: Option<SoundSinks>,
    game_running: bool,
    pub(crate) input_handler: InputHandler,
    command_context: CommandContext,
}

impl<'a, B: Backend + Send> GameEngine<B> {
    pub fn is_game_running(&self) -> bool {
        self.game_running
    }

    pub fn stop_game(&mut self) {
        // Finally disable any loops bound to this flag and allow graceful shutdown
        self.game_running = false
    }

    pub fn rebuild(&mut self) {
        let settings = build_settings();
        // Grab the randomised seed
        let map_seed = settings
            .find_string_setting_value(SETTING_RNG_SEED.to_string())
            .unwrap();
        let seed_copy = map_seed.clone();
        let rng = Seeder::from(map_seed).into_rng();
        self.game_running = false;
        self.levels = init_level_manager(seed_copy, rng);
        self.settings = settings;
    }

    // Updates the game to reflect current settings
    pub(crate) fn update_from_settings(&mut self, settings: Settings) -> Result<(), ErrorWrapper> {
        self.settings = settings;

        let _fog_of_war = self.settings.is_fog_of_war();
        let map_seed = self.settings.get_rng_seed().ok_or(Error::new(
            ErrorKind::NotFound,
            "Failed to retrieve map seed",
        ))?;
        info!("Map seed updated to: {}", map_seed);
        let rng = Seeder::from(map_seed).into_rng();
        self.levels.rng = rng;

        let bg_music_volume = self.settings.get_bg_music_volume();
        if let Some(sinks) = &mut self.sound_sinks {
            sinks.get_bg_sink_mut().configure(bg_music_volume);
        }

        let resolution = self.settings.get_resolution();
        if let Some(res) = resolution.value {
            info!("Re-init UI with resolution: {:?}", res);
            self.ui_wrapper.ui.re_init(Area::from_resolution(res));
        } else {
            // Get the current terminal size and use that for the fullscreen size
            let resolution =
                Resolution::from_rect(self.ui_wrapper.terminal_manager.terminal.get_frame().area());
            info!("Re-init UI with fullscreen resolution: {:?}", resolution);
            self.ui_wrapper
                .ui
                .re_init(Area::from_resolution(resolution));
        }
        Ok(())
    }

    fn setup_sinks(&mut self) -> Result<(), ErrorWrapper> {
        if self.sound_sinks.is_none() {
            // Start the sound sinks and play bg music
            let mut sinks = build_sound_sinks();
            let bg_music_volume = self
                .settings
                .find_u32_setting_value(SETTING_BG_MUSIC.to_string())
                .unwrap();
            sinks.get_bg_sink_mut().configure(bg_music_volume);
            sinks.get_bg_sink_mut().play();
            self.sound_sinks = Some(sinks);
        }
        Ok(())
    }

    pub fn init(&mut self) -> Result<(), ErrorWrapper> {
        self.setup_sinks()?;

        let ui_wrapper = &mut self.ui_wrapper;
        let ui = &mut ui_wrapper.ui;
        let terminal_manager = &mut ui_wrapper.terminal_manager;

        let resolution_option = self
            .settings
            .find_dropdown_setting_value(SETTING_RESOLUTION.to_string())
            .unwrap();

        let resolution_value = resolution_option.value.clone();
        terminal_manager.draw(|frame| {
            let frame_area: Area;
            if resolution_option.display_name == "FULLSCREEN" {
                info!(
                    "FULLSCREEN resolution selected. Using frame size: {:?}",
                    frame.area()
                );
                frame_area = Area::from_rect(frame.area());
            } else {
                let res_value = resolution_value.unwrap();
                info!("resolution selected. Using resolution: {:?}", res_value);
                frame_area = Area::from_resolution(res_value)
            }
            ui.init(frame_area);
        })?;

        let ui_layout = &mut ui.ui_layout;
        let ui_layout = ui_layout
            .as_mut()
            .ok_or("Failed to get ui_layout, has it been initialised?")
            .unwrap();
        terminal_manager.draw(|frame| {
            ui_layout.init_areas(frame.area());
        })?;

        Ok(())
    }

    // TODO remove testing/dev characters
    fn initialise_characters(&mut self) -> Result<(), ErrorWrapper> {
        info!("Building player...");
        let player_pattern_result = CharacterPattern::new_player();
        if player_pattern_result.is_err() {
            return Err(player_pattern_result.unwrap_err());
        }
        let player =
            CharacterBuilder::new(player_pattern_result.unwrap()).build(String::from("Player"));
        info!("Building NPCs...");
        let npc_pattern_result = CharacterPattern::goblin();
        if npc_pattern_result.is_err() {
            return Err(npc_pattern_result.unwrap_err());
        }
        let test_npc =
            CharacterBuilder::new(npc_pattern_result.unwrap()).build(String::from("Ruggo"));

        let characters = Characters::new(Some(player), vec![test_npc]);
        // Uncomment to use character creation
        //let mut updated_character = self.show_character_creation(characters.get(0).unwrap().clone())?;
        self.levels.get_level_mut().characters = characters;
        let spawn_room = respawn_player(self, LevelChange::DOWN);
        return if let Some(sr) = spawn_room {
            respawn_npcs(self, sr.clone());
            self.build_testing_inventory();
            Ok(())
        } else {
            ErrorWrapper::internal_result(String::from(
                "Player was not properly spawned/no player spawn room returned!",
            ))
        };
    }

    async fn generate_map(&mut self) -> Result<CommandResult<Map>, ErrorWrapper> {
        let mut generate_map_command = GenerateMapCommand {};
        // Build the main state provided to all commands
        let command_state = CommandState {
            levels: &mut self.levels,
            ui_wrapper: &mut self.ui_wrapper,
            settings: self.settings.clone(),
        };
        return generate_map_command.execute(command_state).await;
    }

    async fn initialise(&mut self) -> Result<(), ErrorWrapper> {
        self.ui_wrapper
            .print_and_re_render(String::from("Generating a new level.."))?;

        let command_result = self.generate_map().await.unwrap();
        self.levels.add_level(command_result.result);
        return match self.initialise_characters() {
            Err(e) => Err(e),
            Ok(_) => {
                info!("Map generated successfully");
                Ok(())
            }
        };
    }

    pub fn add_or_update_additional_widgets(&mut self) {
        let additional_widgets = self.ui_wrapper.ui.get_standard_widgets();
        if additional_widgets.is_empty() {
            let level_number = self.levels.get_current_level() as i32 + 1;
            let level = self.levels.get_level_mut();
            let player = level.characters.get_player_mut().unwrap();
            let stat_line = CharacterStatLineWidget::new(
                level_number,
                player.get_health(),
                player.get_details(),
                player.get_inventory_mut().get_loot_value(),
            );
            self.ui_wrapper
                .ui
                .add_standard_widget(StandardWidgetType::StatLine(stat_line));

            let map_usage_line = UsageLineWidget::new();
            self.ui_wrapper
                .ui
                .add_standard_widget(StandardWidgetType::UsageLine(map_usage_line));

            let console_area = self
                .ui_wrapper
                .ui
                .ui_layout
                .as_ref()
                .unwrap()
                .get_ui_areas(LayoutType::StandardSplit)
                .get_area(UI_AREA_NAME_CONSOLE)
                .unwrap()
                .area;

            let adjusted_text_width = console_area.width - 2;
            let length: i8 = if adjusted_text_width >= i8::MAX as u16 {
                i8::MAX
            } else {
                adjusted_text_width as i8
            };
            let console_widget = StatefulWidgetType::Console(
                // Input padding of 1 to prevent writing on the borders
                ConsoleInputState::new(length, String::new(), 1),
            );
            self.ui_wrapper.ui.add_stateful_widget(console_widget);
        } else {
            let widgets_mut = self.ui_wrapper.ui.get_standard_widgets_mut();
            match widgets_mut.get_mut(0) {
                Some(StandardWidgetType::StatLine(s)) => {
                    let level_number = self.levels.get_current_level() as i32 + 1;
                    let level = self.levels.get_level_mut();
                    let player = level.characters.get_player_mut().unwrap();
                    s.set_health(player.get_health());
                    s.set_level(level_number);
                    s.set_loot_score(player.get_inventory_mut().get_loot_value());
                }
                _ => {}
            }
        }
    }

    pub(crate) async fn start_game(&mut self) -> Result<CommandResult<TurnOutcome>, ErrorWrapper> {
        let mut generated = false;
        while !generated {
            let init_result = self.initialise().await;
            match init_result {
                Ok(()) => {
                    info!("Engine initialised...");
                    generated = true;
                    self.game_running = true;
                }
                Err(e) => {
                    // Rebuild the engine to reset the seed and try again
                    log::error!(
                        "Initialisation failed with error {}. Trying another map seed...",
                        e
                    );
                    let mut error_dialog = DialogCommand::new(String::from(
                        "Initialisation failed, trying another map seed...",
                    ));
                    let command_state = CommandState {
                        levels: &mut self.levels,
                        ui_wrapper: &mut self.ui_wrapper,
                        settings: self.settings.clone(),
                    };
                    error_dialog.execute(command_state).await?;
                    self.rebuild();
                }
            }
        }

        game_loop(self).await
    }

    fn build_testing_inventory(&mut self) {
        let player = self
            .levels
            .get_level_mut()
            .characters
            .get_player_mut()
            .unwrap();
        player.set_inventory(build_dev_player_inventory());
    }

    async fn attempt_player_movement(&mut self, side: Side) -> PlayerMovementResult {
        let levels = &mut self.levels;
        let level = levels.get_level_mut();
        let updated_position = level.find_player_side_position(side).clone();
        match updated_position {
            Some(pos) => {
                let level_change;
                if let Some(m) = &level.map {
                    if m.is_traversable(pos) {
                        let player = level.characters.get_player_mut().unwrap();
                        player.set_position(pos);
                    }

                    if let Some(room) = m
                        .rooms
                        .iter()
                        .find(|r| r.get_inside_area().contains_position(pos))
                    {
                        // Future TODO move to a specific controller instead?
                        level_change = self
                            .ui_wrapper
                            .check_room_entry_exits(level.clone(), room, pos)
                            .await;
                        let must_generate_map = levels.must_build_level(level_change.clone());
                        return PlayerMovementResult {
                            must_generate_map,
                            level_change: Some(level_change),
                        };
                    }
                }
            }
            _ => {}
        }
        return PlayerMovementResult {
            must_generate_map: false,
            level_change: None,
        };
    }

    async fn handle_game_over(&mut self) -> Result<CommandResult<TurnOutcome>, ErrorWrapper> {
        let player_score = self
            .levels
            .get_level_mut()
            .characters
            .get_player_mut()
            .unwrap()
            .get_inventory_mut()
            .get_loot_value();
        let mut game_over_command = GameOverChoicesCommand::new(format!(
            "You left the dungeon.\nLoot Total: {}",
            player_score.describe_formally()
        ));

        // Build the main state provided to all commands
        let command_state = CommandState {
            levels: &mut self.levels,
            ui_wrapper: &mut self.ui_wrapper,
            settings: self.settings.clone(),
        };
        game_over_command.execute(command_state).await
    }

    pub(crate) async fn handle_player_movement(
        &mut self,
        side: Side,
    ) -> Result<CommandResult<TurnOutcome>, ErrorWrapper> {
        let movement_result: PlayerMovementResult = self.attempt_player_movement(side).await;

        // If the player move results in an up/down level movement, handle this
        let level_change_option = movement_result.level_change.clone();
        if let Some(level_change) = level_change_option {
            let mut map: Option<Map> = None;
            if movement_result.must_generate_map {
                map = Some(self.generate_map().await.unwrap().result);
            }
            let levels = &mut self.levels;

            let change_level = levels.change_level(level_change.clone(), map);
            match change_level {
                Ok(result) => match result {
                    LevelChangeResult::LevelChanged => {
                        respawn_player(self, level_change);
                    }
                    LevelChangeResult::OutOfDungeon => {
                        let choice = self.handle_game_over().await?;
                        return Ok(choice);
                    }
                },
                _ => {}
            }
        }
        return Ok(CommandResult::for_done(Nothing));
    }

    pub(crate) async fn re_render_all(&mut self) -> Result<(), ErrorWrapper> {
        let ui_wrapper = &mut self.ui_wrapper;
        let level = self.levels.get_level_mut();
        let _ = ui_wrapper.init_map_widget(level);
        ui_wrapper.re_render_all(level.clone())
    }

    pub(crate) async fn player_turn(&mut self) -> Result<CommandResult<TurnOutcome>, ErrorWrapper> {

        let command_result = match self.command_context {
            CommandContext::MapView(_) => {
                // If we're in the map view, handle inputs for each turn
                let key = self
                    .ui_wrapper
                    .terminal_event_handler
                    .next_key()
                    .await
                    .expect("Should return Key input");
                self.handle_turn_input(key).await?
            },
            _ => {
                // Otherwise keep executing the current command
                self.execute_existing_command().await?
            }
        };

        match command_result.command_intent {
            CommandIntent::Continue => {
                // No-op
            },
            // Return to the standard MapView context when a command completes
            CommandIntent::Done => {
                self.command_context = CommandContext::MapView(None);
            }
        }

        Ok(command_result)
    }

    fn build_command_for_action(&self, action: PlayerAction) -> CommandContext {
        match action {
            PlayerAction::ShowCharacterInfo => {
                // TODO Pass through bindings?
                //  let key_bindings = &mut self.settings.key_bindings.command_specific_key_bindings.inventory_key_bindings;
                //  let bindings = key_bindings.get_bindings();
                //  let _input = bindings.get(&key);
                CommandContext::CharacterInfo(CharacterInfoCommand {
                    widget_data: None,
                    container_widget_commands: None,
                })
            }
            PlayerAction::DevBeginCombat => {
                let level = self.levels.get_level();
                let characters = &level.characters;
                let player = characters.get_player().unwrap().clone();
                let mut npcs = Vec::new();
                npcs.push(characters.get_npcs().first().unwrap().clone());
                let battle_characters = Characters::new(Some(player), npcs);

                CommandContext::Combat(
                    CombatCommand {
                        combat: CombatData::new(
                            battle_characters
                        )
                    }
                )
            }
            PlayerAction::LookAround => CommandContext::Look(LookCommand {
                bindings: self
                    .settings
                    .key_bindings
                    .command_specific_key_bindings
                    .look_key_bindings
                    .clone(),
            }),
            PlayerAction::OpenNearby => CommandContext::Open(OpenCommand {
                key_bindings: self
                    .settings
                    .key_bindings
                    .command_specific_key_bindings
                    .open_key_bindings
                    .clone(),
                containers_data: CurrentContainersData::new(),
            }),
            PlayerAction::MovePlayer(side) => CommandContext::MapView(Some(side.clone())),
            PlayerAction::Escape => {
                let is_game_running = self.is_game_running();
                let command = MenuCommand {
                    menu: menu::build_start_menu(is_game_running),
                };
                CommandContext::Menu(command)
            }
        }
    }

    pub async fn handle_turn_input(
        &mut self,
        key: KeyCode,
    ) -> Result<CommandResult<TurnOutcome>, ErrorWrapper> {
        let action_result = &mut self.input_handler.handle_input(key).await;
        if let Some(action) = action_result {
            let command_context = self.build_command_for_action(action.clone());
            self.command_context = command_context;
            return self.execute_existing_command().await;
        }
        Ok(CommandResult::for_done(Nothing))
    }

    pub async fn execute_existing_command(
        &mut self,
    ) -> Result<CommandResult<TurnOutcome>, ErrorWrapper> {
        // Build the main state provided to all commands
        let command_state = CommandState {
            levels: &mut self.levels,
            ui_wrapper: &mut self.ui_wrapper,
            settings: self.settings.clone(),
        };

        // Handle execution (and re-execution) of the command depending on current context
        // This will continue until we reach one of the exit results from the command
        let mut command_intent: CommandIntent = CommandIntent::Continue;
        match self.command_context {
            CommandContext::MapView(ref side_result) => {
                if let Some(side) = side_result {
                    let outcome = self.handle_player_movement(side.clone()).await?;
                    return Ok(outcome);
                }
            }
            CommandContext::CharacterInfo(ref mut command) => {
                command_intent = command.execute(command_state).await?.command_intent;
            }
            CommandContext::GenerateMap(ref mut command) => {
                command_intent = command.execute(command_state).await?.command_intent;
            }
            CommandContext::Combat(ref mut command) => {
                command_intent = command.execute(command_state).await?.command_intent;
            }
            CommandContext::Open(ref mut command) => {
                command_intent = command.execute(command_state).await?.command_intent;
            }
            CommandContext::Look(ref mut command) => {
                command_intent = command.execute(command_state).await?.command_intent;
            }
            CommandContext::Menu(ref mut command) => {
                // Hide additional widgets when paused
                command_state.ui_wrapper.ui.render_additional = false;

                let menu_result = command.execute(command_state).await?;

                match menu_result.result.side_effect {
                    MenuSideEffect::Nothing => {}
                    MenuSideEffect::EngineSettingsModified(settings) => {
                        self.update_from_settings(settings)
                            .expect("Failed to update from settings");
                    }
                }

                if let Some(ref menu_choice) = menu_result.result.menu_choice {
                    match menu_choice {
                        MenuChoice::PlayOrResume => {
                            // Re-enable additional widgets now
                            self.ui_wrapper.ui.render_additional = true;
                            return Ok(CommandResult::for_done(Nothing));
                        }
                        MenuChoice::Quit => {
                            self.stop_game();
                            return Ok(CommandResult::for_done(ExitToMenu));
                        }
                        _ => {
                            // anything else handled by the menu command
                            return Ok(CommandResult::for_done(Nothing));
                        }
                    }
                }

                command_intent = menu_result.command_intent
            }
            CommandContext::GameOver(_) => {
                // TODO
            }
            CommandContext::Dialog(_) => {
                // TODO
            }
        }

        return Ok(CommandResult {
            result: Nothing,
            command_intent: command_intent,
        });
    }
}

pub fn build_game_engine<'a, B: Backend>(
    terminal_manager: TerminalManager<B>,
) -> Result<GameEngine<B>, ErrorWrapper> {
    let ui = build_ui();
    let settings = build_settings();
    let key_bindings = settings.key_bindings.clone();
    let rng_seed = settings.get_rng_seed().ok_or(Error::new(
        ErrorKind::NotFound,
        "Failed to retrieve the RNG seed value!",
    ))?;
    let seed_copy = rng_seed.clone();
    let rng = Seeder::from(rng_seed).into_rng();
    let terminal_event_handler = TerminalEventHandler::new();
    Ok(GameEngine {
        levels: init_level_manager(seed_copy, rng),
        settings,
        ui_wrapper: UIWrapper {
            ui,
            terminal_manager,
            terminal_event_handler,
        },
        sound_sinks: None,
        game_running: false,
        input_handler: InputHandler::new(key_bindings),
        command_context: CommandContext::MapView(None),
    })
}

pub fn build_test_game_engine<'a, B: Backend>(
    levels: Levels,
    terminal_manager: TerminalManager<B>,
) -> Result<GameEngine<B>, ErrorWrapper> {
    let ui = build_ui();
    let settings = build_settings();
    let key_bindings = settings.key_bindings.clone();
    let terminal_event_handler = TerminalEventHandler::new();
    Ok(GameEngine {
        levels,
        settings,
        ui_wrapper: UIWrapper {
            ui,
            terminal_manager,
            terminal_event_handler,
        },
        sound_sinks: None,
        game_running: false,
        input_handler: InputHandler::new(key_bindings),
        command_context: CommandContext::MapView(None),
    })
}

struct PlayerMovementResult {
    must_generate_map: bool,
    level_change: Option<LevelChange>,
}
