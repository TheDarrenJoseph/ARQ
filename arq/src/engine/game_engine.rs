use crate::engine::command::game_over_command::{GameOverChoice, GameOverCommand};
use crate::engine::command::combat_command::CombatCommand;
use crate::character::battle::Battle;
use crate::character::builder::character_builder::{build_dev_player_inventory, CharacterBuilder, CharacterPattern};
use crate::character::characters::Characters;
use crate::engine::command::character_info::CharacterInfoCommand;
use crate::engine::command::command::Command;
use crate::engine::command::command::CommandPlayerAction;
use crate::engine::command::generate_map::GenerateMapCommand;
use crate::engine::command::look_command::LookCommand;
use crate::engine::command::open_command::OpenCommandNew;
use crate::engine::command::util::CurrentContainersData;
use crate::engine::engine_helpers::game_loop::game_loop;
use crate::engine::engine_helpers::input_handler::InputHandler;
use crate::engine::engine_helpers::menu::menu_command;
use crate::engine::engine_helpers::spawning::{respawn_npcs, respawn_player};
use crate::engine::level::{init_level_manager, LevelChange, LevelChangeResult, Levels};
use crate::error::errors::ErrorWrapper;
use crate::map::position::{Area, Side};
use crate::map::Map;
use crate::settings::{build_settings, Settings, SETTING_BG_MUSIC, SETTING_RESOLUTION, SETTING_RNG_SEED};
use crate::sound::sound::{build_sound_sinks, SoundSinks};
use crate::terminal::terminal_manager::TerminalManager;
use crate::ui::bindings::action_bindings::PlayerAction;
use crate::ui::bindings::input_bindings::KeyBindings;
use crate::ui::resolution::Resolution;
use crate::ui::ui::{build_ui, MenuChoice};
use crate::ui::ui_wrapper::UIWrapper;
use crate::view::View;
use crate::widget::standard::character_stat_line::CharacterStatLineWidget;
use crate::widget::standard::usage_line::UsageLineWidget;
use crate::widget::{StandardWidgetType, StatefulWidgetType};
use log::info;
use rand_seeder::Seeder;
use ratatui::backend::Backend;
use std::io::{Error, ErrorKind};
use termion::event::Key;
use crate::engine::command::dialog_command::DialogCommand;
use crate::engine::event::ui::TerminalEventHandler;
use crate::ui::ui::MenuChoice::PlayOrResume;
use crate::ui::ui_areas::UI_AREA_NAME_CONSOLE;
use crate::ui::ui_layout::LayoutType;
use crate::widget::stateful::button_widget::build_button;
use crate::widget::stateful::console_input_widget::ConsoleInputState;
use crate::widget::widgets::WidgetList;

pub struct GameEngine<B: 'static + Backend>  {
    pub ui_wrapper : UIWrapper<B>,
    pub(crate) settings: Settings,
    pub levels: Levels,
    sound_sinks: Option<SoundSinks>,
    game_running : bool,
    pub(crate) input_handler: InputHandler
}

impl <B : Backend + Send> GameEngine<B> {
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
        let map_seed = settings.find_string_setting_value(SETTING_RNG_SEED.to_string()).unwrap();
        let seed_copy = map_seed.clone();
        let rng = Seeder::from(map_seed).into_rng();
        self.game_running = false;
        self.levels = init_level_manager(seed_copy, rng);
        self.settings = settings;
    }


    // Updates the game to reflect current settings
    pub(crate) fn update_from_settings(&mut self) -> Result<(), ErrorWrapper>  {
        let _fog_of_war = self.settings.is_fog_of_war();
        let map_seed = self.settings.get_rng_seed().ok_or( Error::new(ErrorKind::NotFound, "Failed to retrieve map seed"))?;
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
            let resolution = Resolution::from_rect(self.ui_wrapper.terminal_manager.terminal.get_frame().size());
            info!("Re-init UI with fullscreen resolution: {:?}", resolution);
            self.ui_wrapper.ui.re_init(Area::from_resolution(resolution));
        }
        Ok(())
    }

    fn setup_sinks(&mut self) -> Result<(), ErrorWrapper> {
        if self.sound_sinks.is_none() {
            // Start the sound sinks and play bg music
            let mut sinks = build_sound_sinks();
            let bg_music_volume = self.settings.find_u32_setting_value(SETTING_BG_MUSIC.to_string()).unwrap();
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

        let resolution_option = self.settings.find_dropdown_setting_value(SETTING_RESOLUTION.to_string()).unwrap();

        let resolution_value = resolution_option.value.clone();
        terminal_manager.terminal.draw(|frame| {
            let frame_area: Area;
            if resolution_option.display_name == "FULLSCREEN" {
                info!("FULLSCREEN resolution selected. Using frame size: {:?}", frame.size());
                frame_area = Area::from_rect(frame.size());
            } else {
                let res_value = resolution_value.unwrap();
                info!("resolution selected. Using resolution: {:?}", res_value);
                frame_area = Area::from_resolution(res_value)
            }
            ui.init(frame_area);
        })?;

        let ui_layout = &mut ui.ui_layout;
        let ui_layout = ui_layout.as_mut().ok_or("Failed to get ui_layout, has it been initialised?").unwrap();
        terminal_manager.terminal.draw(|frame| {
            ui_layout.init_areas(frame.size());
        })?;

        Ok(())
    }


    // TODO remove testing/dev characters
    fn initialise_characters(&mut self) -> Result<(), ErrorWrapper> {
        info!("Building player...");
        let player_pattern_result = CharacterPattern::new_player();
        if player_pattern_result.is_err() {
            return Err(player_pattern_result.unwrap_err())
        }
        let player = CharacterBuilder::new(player_pattern_result.unwrap()).build(String::from("Player"));
        info!("Building NPCs...");
        let npc_pattern_result = CharacterPattern::goblin();
        if npc_pattern_result.is_err() {
            return Err(npc_pattern_result.unwrap_err())
        }
        let test_npc = CharacterBuilder::new(npc_pattern_result.unwrap()).build(String::from("Ruggo"));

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
            ErrorWrapper::internal_result(String::from("Player was not properly spawned/no player spawn room returned!"))
        }
    }

    async fn generate_map(&mut self) -> Result<Map, ErrorWrapper> {
        let mut generate_map_command = GenerateMapCommand {
            levels: &mut self.levels,
            ui: &mut self.ui_wrapper.ui,
            terminal_manager: &mut self.ui_wrapper.terminal_manager,
            terminal_event_handler: &mut self.ui_wrapper.terminal_event_handler
        };

        return generate_map_command.execute().await;
    }

    async fn initialise(&mut self) -> Result<(), ErrorWrapper> {
        self.ui_wrapper.print_and_re_render(String::from("Generating a new level.."))?;

        let map = self.generate_map().await.unwrap();
        self.levels.add_level(map);
        return match self.initialise_characters() {
            Err(e) => {
                Err(e)
            },
            Ok(_) => {
                info!("Map generated successfully");
                Ok(())
            },
        }
    }

    fn add_or_update_additional_widgets(&mut self) {
        let additional_widgets = self.ui_wrapper.ui.get_standard_widgets();
        if additional_widgets.is_empty() {
            let level_number = self.levels.get_current_level() as i32 + 1;
            let level = self.levels.get_level_mut();
            let player = level.characters.get_player_mut().unwrap();
            let stat_line = CharacterStatLineWidget::new(
                level_number,
                player.get_health(),
                player.get_details(),
                player.get_inventory_mut().get_loot_value());
            self.ui_wrapper.ui.add_standard_widget(StandardWidgetType::StatLine(stat_line));
            
            let map_usage_line = UsageLineWidget::new();
            self.ui_wrapper.ui.add_standard_widget(StandardWidgetType::UsageLine(map_usage_line));


            let console_area = self.ui_wrapper.ui.ui_layout.as_ref().unwrap()
                .get_ui_areas(LayoutType::StandardSplit)
                .get_area(UI_AREA_NAME_CONSOLE).unwrap()
                .area;

            let adjusted_text_width = console_area.width - 2;
            let length : i8 = if adjusted_text_width >= i8::MAX as u16 { i8::MAX } else { adjusted_text_width as i8 };
            let console_widget = StatefulWidgetType::Console(
                // Input padding of 1 to prevent writing on the borders
                ConsoleInputState::new(length, String::new(), 1)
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

    pub(crate) async fn start_game(&mut self) -> Result<Option<GameOverChoice>, ErrorWrapper>{
        let mut generated = false;
        while !generated {
            let init_result = self.initialise().await;
            match init_result {
                Ok(()) => {
                    info!("Engine initialised...");
                    generated = true;
                    self.game_running = true;
                },
                Err(e) => {
                    // Rebuild the engine to reset the seed and try again
                    log::error!("Initialisation failed with error {}. Trying another map seed...", e);
                    let mut error_dialog = DialogCommand::new(
                        String::from("Initialisation failed, trying another map seed..."),
                        &mut self.ui_wrapper.terminal_manager,
                        &mut self.ui_wrapper.terminal_event_handler,
                    );
                    error_dialog.execute().await?;
                    self.rebuild();
                }
            }
        }

        while self.game_running {
            self.add_or_update_additional_widgets();
            self.ui_wrapper.ui.show_console();

            let level = self.levels.get_level_mut();

            // match self.ui_wrapper.draw_map_view(level) {
            //             //     Err(e) => {
            //             //         log::error!("Error when attempting to draw map: {}", e);
            //             //         return Err(e.into());
            //             //     }
            //             //     _ => {
            //             //     }
            //             // }

            let result = game_loop(self).await?;
            if result.is_some() {
                return Ok(result);
            }
        }
        //self.terminal_manager.terminal.clear()?;
        Ok(None)
    }

    fn build_testing_inventory(&mut self) {
        let player = self.levels.get_level_mut().characters.get_player_mut().unwrap();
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

                    if let Some(room) = m.rooms.iter()
                        .find(|r| r.get_inside_area().contains_position(pos)) {
                        // Future TODO move to a specific controller instead?
                        level_change = self.ui_wrapper.check_room_entry_exits(level.clone(), room, pos).await;
                        let must_generate_map = levels.must_build_level(level_change.clone());
                        return PlayerMovementResult { must_generate_map, level_change: Some(level_change) };
                    }
                }

            }
            _ => {}
        }
        return PlayerMovementResult { must_generate_map: false, level_change: None };
    }

    async fn handle_game_over(&mut self) -> Result<Option<GameOverChoice>, ErrorWrapper> {
        let player_score = self.levels.get_level_mut().characters.get_player_mut().unwrap().get_inventory_mut().get_loot_value();
        let mut game_over_command = GameOverCommand::new(
            format!("You left the dungeon.\nLoot Total: {}", player_score),
            &mut self.ui_wrapper.terminal_manager,
            &mut self.ui_wrapper.terminal_event_handler
        );

        let result = game_over_command.execute().await?;
        if let Some(game_over_choice) = result.view_specific_result {
            return Ok(Some(game_over_choice));
        }
        return Ok(None)
    }

    pub(crate) async fn handle_player_movement(&mut self, side: Side) -> Result<Option<GameOverChoice>, ErrorWrapper> {
        let movement_result : PlayerMovementResult = self.attempt_player_movement(side).await;

        // If the player move results in an up/down level movement, handle this
        let level_change_option = movement_result.level_change.clone();
        if let Some(level_change) = level_change_option {
            let mut map : Option<Map> = None;
            if movement_result.must_generate_map {
                map = Some(self.generate_map().await.unwrap());
            }
            let levels = &mut self.levels;

            let change_level = levels.change_level(level_change.clone(), map);
            match change_level {
                Ok(result) => {
                    match result {
                        LevelChangeResult::LevelChanged => {
                            respawn_player(self, level_change);
                        },
                        LevelChangeResult::OutOfDungeon => {
                           return self.handle_game_over().await;
                        }
                    }
                }
                _ => {}
            }
        }
        return Ok(None)
    }
    
    pub(crate) async fn re_render_all(&mut self) -> Result<(), Error> {
        let ui_wrapper = &mut self.ui_wrapper;
        let level = self.levels.get_level_mut();
        let _ = ui_wrapper.init_map_widget(level);
        ui_wrapper.re_render_all(level.clone())
    }

    pub(crate) async fn player_turn(&mut self) -> Result<Option<GameOverChoice>, ErrorWrapper> {
        let key = self.ui_wrapper.terminal_event_handler.next_key().await.expect("Should return Key input");
        self.handle_input(key).await
    }
    
    pub async fn handle_input(&mut self, key: Key) -> Result<Option<GameOverChoice>, ErrorWrapper> {
        let input_handler = &mut self.input_handler;

        let action = input_handler.handle_input(key).await;
        if let Some(a) = action {
            let goc = self.handle_action(a, Some(key)).await?;
            if let Some(goc) = goc {
                return Ok(Some(goc));
            }
        }
        Ok(None)
    }
    
    async fn handle_action(&mut self, action: PlayerAction, input: Option<Key>) -> Result<Option<GameOverChoice>, ErrorWrapper> {
        let level = self.levels.get_level_mut();
        let _ui_wrapper = &mut self.ui_wrapper;
        
        match action {
            PlayerAction::Escape => {
                if let Some(smc) = menu_command(self).await? {
                    match smc {
                        MenuChoice::PlayOrResume => {
                            // We just need to resume here
                            self.ui_wrapper.ui.render_additional = true;
                            return Ok(None);
                        },
                        MenuChoice::Quit => {
                            if self.is_game_running() {
                                self.stop_game();
                            }
                            return Ok(None);
                        },
                        _ => {
                            // anything else handled by the menu command
                            return Ok(None);
                        }
                    }
                } else {
                    Ok(None)
                }
            },
            PlayerAction::DevBeginCombat => {
                let level = self.levels.get_level_mut();

                let characters = &level.characters;
                let player = characters.get_player().unwrap().clone();
                let mut npcs = Vec::new();
                npcs.push(characters.get_npcs().first().unwrap().clone());
                let battle_characters = Characters::new(Some(player), npcs);
                let battle = Battle { characters: battle_characters , in_progress: true };
                let mut command = CombatCommand {
                    level,
                    ui: &mut self.ui_wrapper.ui,
                    terminal_manager: &mut self.ui_wrapper.terminal_manager,
                    battle
                };
                command.execute().await?;
                Ok(None)
            },
            PlayerAction::ShowCharacterInfo => {
                let mut command = CharacterInfoCommand {
                    level,
                    ui: &mut self.ui_wrapper.ui,
                    terminal_manager: &mut self.ui_wrapper.terminal_manager,
                    terminal_event_handler: &mut self.ui_wrapper.terminal_event_handler,
                    widget_data: None,
                    container_widget_commands: None,
                };
                command.execute().await?;
                
                if let Some(key) = input {
                    let key_bindings = &mut self.settings.key_bindings.command_specific_key_bindings.inventory_key_bindings;
                    let bindings = key_bindings.get_bindings();
                    let _input = bindings.get(&key);
                    //command.handle_input(input)?;
                }
                Ok(None)
            }
            PlayerAction::LookAround => {
                let key_bindings = self.settings.key_bindings.command_specific_key_bindings.look_key_bindings.clone();
                let mut command = LookCommand {
                    level,
                    ui: &mut self.ui_wrapper.ui,
                    terminal_manager: &mut self.ui_wrapper.terminal_manager,
                    terminal_event_handler: &mut self.ui_wrapper.terminal_event_handler,
                    bindings: key_bindings.clone()
                };
                command.execute().await?;
                
                if let Some(key) = input {
                    let bindings = key_bindings.get_bindings();
                    let input = bindings.get(&key);
                    command.handle_input(input).await?;
                }
                Ok(None)
            },
            PlayerAction::OpenNearby => {
                let key_bindings = self.settings.key_bindings.command_specific_key_bindings.open_key_bindings.clone();
                
                let mut command = OpenCommandNew {
                    level,
                    ui: &mut self.ui_wrapper.ui,
                    terminal_manager: &mut self.ui_wrapper.terminal_manager,
                    terminal_event_handler: &mut self.ui_wrapper.terminal_event_handler,
                    key_bindings: key_bindings.clone(),
                    containers_data: CurrentContainersData::new()
                };
                match command.execute().await {
                    Result::Ok(..) => {
                        return Ok(None);
                    },
                    Err(error_wrapper) => {
                        return Err(error_wrapper);
                    }
                }
            },
            PlayerAction::MovePlayer(side) => {
                if let Some(game_over_choice) = self.handle_player_movement(side.clone()).await? {
                    return Ok(Some(game_over_choice));
                } else {
                    return Ok(None);
                }
            },
            _ => {
                return Ok(None);
            }
        }
    }

}

pub fn build_game_engine<'a, B: Backend>(terminal_manager : TerminalManager<B>) -> Result<GameEngine<B>, ErrorWrapper> {
    let ui = build_ui();
    let settings = build_settings();
    let key_bindings = settings.key_bindings.clone();
    let rng_seed = settings.get_rng_seed().ok_or(Error::new(ErrorKind::NotFound, "Failed to retrieve the RNG seed value!"))?;
    let seed_copy = rng_seed.clone();
    let rng = Seeder::from(rng_seed).into_rng();
    let terminal_event_handler = TerminalEventHandler::new();
    Ok(
        GameEngine {
            levels: init_level_manager(seed_copy, rng),
            settings,
            ui_wrapper : UIWrapper { ui, terminal_manager, terminal_event_handler },
            sound_sinks: None,
            game_running: false,
            input_handler: InputHandler::new(key_bindings)
        }
    )
}

pub fn build_test_game_engine<'a, B: Backend>(levels: Levels, terminal_manager : TerminalManager<B>) -> Result<GameEngine<B>, ErrorWrapper> {
    let ui = build_ui();
    let settings = build_settings();
    let key_bindings = settings.key_bindings.clone();
    let terminal_event_handler = TerminalEventHandler::new();
    Ok(
        GameEngine { 
            levels,
            settings, 
            ui_wrapper: UIWrapper { ui, terminal_manager, terminal_event_handler },
            sound_sinks: None, 
            game_running: false,
            input_handler: InputHandler::new(key_bindings)
        })
}

struct PlayerMovementResult {
    must_generate_map: bool,
    level_change: Option<LevelChange>
}


