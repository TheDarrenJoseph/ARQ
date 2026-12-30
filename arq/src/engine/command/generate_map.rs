use crate::ErrorWrapper;
use crate::engine::TurnOutcome;
use crate::engine::command::CommandState;
use crate::engine::command::command::{Command, CommandResult};
use crate::engine::event::ui::TerminalEventHandler;
use crate::engine::level::Levels;
use crate::map::Map;
use crate::map::map_generator::MapGenerator;
use crate::progress::MultiStepProgress;
use crate::terminal::terminal_manager::TerminalManager;
use crate::ui::ui::{Draw, UI};
use crate::widget::StandardWidgetType;
use crate::widget::standard::loading_screen::LoadingScreenWidget;
use log::info;
use tokio::join;
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::task::spawn_blocking;

pub struct GenerateMapCommand {}

impl GenerateMapCommand {
    pub async fn generate_map<B: ratatui::backend::Backend>(
        &mut self,
        state: &mut CommandState<'_, B>,
    ) -> Result<CommandResult<GenerateMapResult>, ErrorWrapper> {
        let levels = &mut state.levels;

        let seed = levels.get_seed();
        let (progress_tx, progress_rx) =
            tokio::sync::mpsc::unbounded_channel::<MultiStepProgress>();
        let map_generator = levels.build_map_generator(progress_tx.clone());

        // Step 1 - Create the map generator
        let size_x = map_generator.map.area.width;
        let size_y = map_generator.map.area.height;

        info!(
            "Generating map using RNG seed: {} and size: {}, {}",
            seed, size_x, size_y
        );

        let current_progress = map_generator.progress.clone();
        let loading_screen_widget = LoadingScreenWidget {
            title: String::from("Map Generation"),
            progress: current_progress.clone(),
        };
        // Step 2 -- Register the loading screen widget for Map Generation with the UI
        let standard_widgets = state.ui_wrapper.ui.get_standard_widgets_mut();
        standard_widgets.push(StandardWidgetType::LoadingScreen(loading_screen_widget));

        return Ok(CommandResult::for_continue(GenerateMapResult {
            progress_rx,
            map_generator,
        }));
    }

    pub async fn handle_progress<B: ratatui::backend::Backend>(
        &mut self,
        mut progress_rx: UnboundedReceiver<MultiStepProgress>,
        state: &mut CommandState<'_, B>,
    ) {
        let ui = &mut state.ui_wrapper.ui;
        let mut done = false;
        while !done {
            let widget = ui.get_standard_widgets_mut().iter_mut().find(|w| match w {
                StandardWidgetType::LoadingScreen(_) => true,
                _ => false,
            });

            if let Some(widget_type) = widget {
                match widget_type {
                    StandardWidgetType::LoadingScreen(loading_screen_widget) => {
                        // Keep updating the loading screen widget progress
                        let current_progress_result = progress_rx.recv().await;
                        if let Some(progress) = current_progress_result {
                            info!(
                                "Current map generation progress: {}/{}",
                                progress.get_current_step_number(),
                                progress.step_count()
                            );
                            loading_screen_widget.progress = progress;
                            done = loading_screen_widget.progress.is_done();
                        } else {
                            // Break out if we stop receiving progress
                            break;
                        }
                    }
                    _ => {}
                }
            }

            let _ = state.ui_wrapper.terminal_manager.draw(|frame| {
                ui.draw_loading_screen(frame);
            });
        }
    }
}

pub struct GenerateMapResult {
    pub progress_rx: UnboundedReceiver<MultiStepProgress>,
    pub map_generator: MapGenerator,
}

impl<B: ratatui::backend::Backend + 'static> Command<Map, B> for GenerateMapCommand {
    async fn execute(
        &mut self,
        mut state: CommandState<'_, B>,
    ) -> Result<CommandResult<Map>, ErrorWrapper> {
        let map_result_wrapper = self.generate_map(&mut state).await?;

        let result = map_result_wrapper.result;

        let progress_rx = result.progress_rx;
        let mut map_generator = result.map_generator;

        let map_task_handle = spawn_blocking(|| {
            map_generator.generate();
            map_generator
        });

        let progress_task = self.handle_progress(progress_rx, &mut state);

        let done = join!(progress_task, map_task_handle);
        let done_generator = done.1.unwrap();

        // Update the RNG to avoid it remaining in initial state
        state.levels.rng = done_generator.rng.clone();

        // Block for input as the loading screen asks
        let _key = state
            .ui_wrapper
            .terminal_event_handler
            .next_key()
            .await
            .expect("Should return Key input");

        // Remove the loading screen
        let standard_widgets = state.ui_wrapper.ui.get_standard_widgets_mut();
        let loading_screen_widget_index = standard_widgets
            .iter_mut()
            .position(|w| match w {
                StandardWidgetType::LoadingScreen(_) => true,
                _ => false,
            })
            .expect("Failed to find loading screen widget to remove it from the UI");
        standard_widgets.remove(loading_screen_widget_index);

        return Ok(CommandResult::for_done(done_generator.map.clone()));
    }
}
