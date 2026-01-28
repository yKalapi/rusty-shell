pub enum Command {
    Exit,
    Echo(String, Vec<String>),
    NotFound(String),
}

impl From<(String, Vec<String>)> for Command {
    fn from((command, arguments): (String, Vec<String>)) -> Self {
        match command.as_str() {
            "exit" => Self::Exit,
            "echo" => Self::Echo(command, arguments),
            _ => Self::NotFound(command),
        }
    }
}
