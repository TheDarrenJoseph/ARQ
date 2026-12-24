use std::io;

use ratatui::backend::{Backend, CrosstermBackend, TestBackend};
use ratatui::{CompletedFrame, Terminal};
use crate::error::errors::ErrorWrapper;
use crate::ui::resolution::Resolution;
use crate::ui::ui::UIViewMode::Map;

pub struct TerminalManager<B : Backend> {
    pub terminal : ratatui::Terminal<B>,
}

impl <B : Backend>  TerminalManager<B> {
    pub fn draw<Frame>(&mut self, frame: Frame) -> Result<CompletedFrame<'_>, ErrorWrapper> where Frame: FnOnce(&mut ratatui::Frame<'_>) {
        self.terminal.draw(frame)
            .map_err(|e| ErrorWrapper::from_backend_error(e))
    }
}

pub fn init() -> Result<TerminalManager<CrosstermBackend<io::Stdout>>, ErrorWrapper> {
    let terminal = ratatui::try_init()?;

    log::info!("Terminal initialised.");
    return Ok(TerminalManager { terminal});
}

pub fn init_test(resolution : Resolution) -> Result<TerminalManager<TestBackend>, ErrorWrapper> {
    let backend = TestBackend::new(resolution.width,resolution.height);
    let terminal = Terminal::new(backend).map_err(|e| ErrorWrapper::from_backend_error(e))?;
    let manager = TerminalManager::<TestBackend> { terminal };

    log::info!("Terminal initialised.");
    return Ok(manager);
}
