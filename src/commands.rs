pub enum Command {
    Exit,
    NotFound(String),
}

impl From<String> for Command {
    fn from(user_input: String) -> Self {
        match user_input.trim() {
            "exit" => Self::Exit,
            _ => Self::NotFound(user_input),
        }
    }
}
