use std::io;

use crate::error::errors::ErrorWrapper;
use ratatui::layout::Rect;
use ratatui::CompletedFrame;
use ratatui::Frame;
use termion::event::Key;
use termion::input::TermRead;

use crate::map::position::Area;
use crate::terminal::terminal_manager::TerminalManager;
pub use crate::ui::resolution::MIN_RESOLUTION;
use crate::ui::ui_util::{build_paragraph_multi, check_display_size};


