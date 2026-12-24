use crossterm::event::KeyCode;

pub mod utils;

/*
    Describes a Termion Key Event in a UI friendly way
 */
pub fn describe_key(key: KeyCode) -> String{
    match key {
        KeyCode::Backspace => String::from("Enter"),
        KeyCode::Char(c) => String::from(c),
        _ => format!("{:?}", key),
    }
}

#[cfg(test)]
mod tests {
    use crossterm::event::KeyCode;

    #[test]
    fn describe_key_char() {
        // GIVEN a random KeyCode::Char(c)
        let key = KeyCode::Char('u');

        // WHEN we call to describe this key
        let description = super::describe_key(key);

        // THEN we expect the description to be a literal 'u' character
        assert_eq!("u", description);
    }

    #[test]
    fn describe_key_escape() {
        // GIVEN a KeyCode::Escape (a key that is not represented with a single character)
        let key = KeyCode::Esc;

        // WHEN we call to describe this key
        let description = super::describe_key(key);

        // THEN we expect the description to be "Esc"
        assert_eq!("Esc", description);
    }

    #[test]
    fn describe_key_enter() {
        // GIVEN a KeyCode::Backspace (enter key)
        let key = KeyCode::Backspace;

        // WHEN we call to describe this key
        let description = super::describe_key(key);

        // THEN we expect the description to be "Enter"
        assert_eq!("Enter", description);
    }
}