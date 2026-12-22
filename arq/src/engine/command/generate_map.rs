use crate::engine::command::command::Command;
use crate::engine::level::Levels;
use crate::map::map_generator::MapGenerator;
use crate::map::Map;
use crate::progress::MultiStepProgress;
use crate::terminal::terminal_manager::TerminalManager;
use crate::ui::ui::{Draw, UI};
use crate::widget::standard::loading_screen::LoadingScreenWidget;
use crate::widget::StandardWidgetType;
use crate::ErrorWrapper;
use futures::FutureExt;
use log::info;
use std::future::Future;
use std::io;
use termion::input::TermRead;
use tokio::join;
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::task::spawn_blocking;
use crate::engine::event::ui::TerminalEventHandler;

pub struct GenerateMapCommand<'a, B: 'static + ratatui::backend::Backend> {
    pub levels: &'a mut Levels,
    pub ui: &'a mut UI,
    pub terminal_manager : &'a mut TerminalManager<B>,
    pub terminal_event_handler: &'a mut TerminalEventHandler
}

impl<B: ratatui::backend::Backend> GenerateMapCommand<'_, B> {

    pub async fn generate_map(&mut self) -> Result<GenerateMapResult, ErrorWrapper> {
        let seed = self.levels.get_seed();
        let (progress_tx, progress_rx) = tokio::sync::mpsc::unbounded_channel::<MultiStepProgress>();
        let map_generator =self.levels.build_map_generator(progress_tx.clone());

        // Step 1 - Create the map generator
        let size_x = map_generator.map.area.width;
        let size_y = map_generator.map.area.height;

        info!("Generating map using RNG seed: {} and size: {}, {}", seed, size_x, size_y);

        let current_progress = map_generator.progress.clone();
        let loading_screen_widget = LoadingScreenWidget {
            title: String::from("Map Generation"),
            progress: current_progress.clone()
        };
        // Step 2 -- Register the loading screen widget for Map Generation with the UI
        let standard_widgets = self.ui.get_standard_widgets_mut();
        standard_widgets.push(
            StandardWidgetType::LoadingScreen(
                loading_screen_widget
            )
        );

        return Ok(
            GenerateMapResult {
                progress_rx,
                map_generator
            }
        )
    }

    pub async fn handle_progress(&mut self, mut progress_rx: UnboundedReceiver<MultiStepProgress>)  {
        let ui = &mut self.ui;
        let mut done = false;
        while !done {
            let widget =ui.get_standard_widgets_mut().iter_mut().find(|w| match w {
                StandardWidgetType::LoadingScreen(_) => true,
                _ => false
            });

            if let Some(widget_type) = widget {
                match widget_type {
                    StandardWidgetType::LoadingScreen(loading_screen_widget) => {
                        // Keep updating the loading screen widget progress
                        let current_progress_result = progress_rx.recv().await;
                        if let Some(progress) = current_progress_result {
                            info!("Current map generation progress: {}/{}", progress.get_current_step_number(), progress.step_count());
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

            let _ = self.terminal_manager.terminal.draw(|frame| {
                ui.draw_loading_screen(frame);
            });
        }
    }
}

pub struct GenerateMapResult {
    pub progress_rx: UnboundedReceiver<MultiStepProgress>,
    pub map_generator: MapGenerator
}

impl<B: ratatui::backend::Backend> Command<Map> for GenerateMapCommand<'_, B> {

    async fn execute(&mut self) -> Result<Map, ErrorWrapper> {
        let map_result_wrapper = self.generate_map().await?;

        let progress_rx = map_result_wrapper.progress_rx;
        let mut map_generator = map_result_wrapper.map_generator;

        let map_task_handle = spawn_blocking(|| {
            map_generator.generate();
            map_generator
        });

        let progress_task = self.handle_progress(progress_rx);

        let done = join!(progress_task, map_task_handle);
        let done_generator = done.1.unwrap();

        // Update the RNG to avoid it remaining in initial state
        self.levels.rng = done_generator.rng.clone();

        // Block for input as the loading screen asks
        let key = self.terminal_event_handler.next_key().await.expect("Should return Key input");

        // Remove the loading screen
        let standard_widgets = self.ui.get_standard_widgets_mut();
        let loading_screen_widget_index =  standard_widgets.iter_mut().position(|w| match w {
            StandardWidgetType::LoadingScreen(_) => true,
            _ => false
        }).expect("Failed to find loading screen widget to remove it from the UI");
        standard_widgets.remove(loading_screen_widget_index);

        return Ok(done_generator.map.clone());
    }
}