use crate::global_flags::ENTER_KEY;
use crossterm::event::KeyCode;
use ratatui::style::{Color, Style};
use ratatui::widgets::{Block, Borders, List, ListItem};

pub struct Menu {
    pub menu_titles: Vec<String>,
    pub highlight_text: Option<String>,
    pub selection: usize,
    pub selected: bool,
    pub exit: bool,
}

pub trait ToList {
    fn to_list(&self) -> List<'_>;
}

pub trait Selection {
    fn select_up(&mut self);
    fn select_down(&mut self);
    fn handle_input(&mut self, key: crossterm::event::KeyCode);
}

impl ToList for Menu {
    fn to_list(&self) -> List<'_> {
        let menu_items: Vec<ListItem> = self
            .menu_titles
            .iter()
            .cloned()
            .map(ListItem::new)
            .collect();
        let mut list = List::new(menu_items)
            .block(Block::default().borders(Borders::NONE))
            .style(Style::default().fg(Color::White))
            .highlight_style(Style::default().fg(Color::Red));

        if let Some(h_text) = &self.highlight_text.as_ref() {
            list = list.highlight_symbol(h_text.as_str());
        }
        list
    }
}

impl Selection for Menu {
    fn select_up(&mut self) {
        if self.selection > 0 {
            self.selection -= 1;
        }
    }

    fn select_down(&mut self) {
        if self.selection < self.menu_titles.len() - 1 {
            self.selection += 1;
        }
    }

    fn handle_input(&mut self, key: crossterm::event::KeyCode) {
        self.selected = false;
        match key {
            //KeyCode::Esc => {
            //    self.exit = true;
            //}
            ENTER_KEY => {
                self.selected = true;
            }
            KeyCode::Char(c) => {
                log::info!("Inputted: '{}'", c);
            }
            KeyCode::Up => {
                self.select_up();
            }
            KeyCode::Down => {
                self.select_down();
            }
            KeyCode::Right => {
                self.selected = true;
            }
            _ => {
                log::info!("{}", format!("Unknown input: {:?}", key));
            }
        }
    }
}

pub fn build_start_menu(game_started: bool) -> Menu {
    let play_or_resume = if game_started {
        "Resume".to_owned()
    } else {
        "Play".to_owned()
    };
    let exit_or_quit = if game_started {
        "Exit to menu".to_owned()
    } else {
        "Quit".to_owned()
    };
    let titles = vec![
        play_or_resume,
        "Settings".to_owned(),
        "Info".to_owned(),
        exit_or_quit,
    ];
    let prompt = Some("-> ".to_owned());
    let menu = Menu {
        menu_titles: titles,
        highlight_text: prompt,
        selection: 0,
        selected: false,
        exit: false,
    };
    menu
}

#[cfg(test)]
mod tests {
    use crate::menu::{Menu, Selection};

    fn build_test_menu() -> Menu {
        let titles = vec!["A".to_owned(), "B".to_owned(), "C".to_owned()];
        Menu {
            menu_titles: titles,
            highlight_text: None,
            selection: 0,
            selected: false,
            exit: false,
        }
    }

    #[test]
    fn test_menu_select_up() {
        // GIVEN a menu of 3 choices
        let mut menu = build_test_menu();
        // AND the initial selection is index 1
        menu.selection = 1;

        // WHEN we call to select_up
        menu.select_up();

        // THEN we expect the selection to be at the lowest index
        assert_eq!(0, menu.selection);
    }

    #[test]
    fn test_menu_select_up_upper_bound() {
        // GIVEN a menu of 3 choices
        let mut menu = build_test_menu();
        // AND the initial selection is index 0
        assert_eq!(0, menu.selection);

        // WHEN we call to select_up
        menu.select_up();

        // THEN we expect the selection to remain unchanged
        assert_eq!(0, menu.selection);
    }

    #[test]
    fn test_menu_select_down() {
        // GIVEN a menu of 3 choices
        let mut menu = build_test_menu();
        // AND the initial selection is index 0
        assert_eq!(0, menu.selection);

        // WHEN we call to select_down
        menu.select_down();

        // THEN we expect the selection to increment by 1
        assert_eq!(1, menu.selection);
    }

    #[test]
    fn test_menu_select_down_lower_bound() {
        // GIVEN a menu of 3 choices
        let mut menu = build_test_menu();
        // AND the initial selection is index 0
        assert_eq!(0, menu.selection);

        // WHEN we call to select_down
        for _ in 0..3 {
            menu.select_down();
        }

        // THEN we expect the selection to be at the lowest possible index of 2
        assert_eq!(2, menu.selection);
    }
}
