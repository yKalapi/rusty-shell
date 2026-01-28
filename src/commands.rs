pub mod built_in_type;
pub mod echo;

pub type CommandArguments = Vec<String>;
pub enum Command {
    Exit,
    Echo(CommandArguments),
    Type(CommandArguments),
    NotFound(String),
}

impl From<(String, CommandArguments)> for Command {
    fn from((command, arguments): (String, CommandArguments)) -> Self {
        match command.as_str() {
            "exit" => Self::Exit,
            "echo" => Self::Echo(arguments),
            "type" => Self::Type(arguments),
            _ => Self::NotFound(command),
        }
    }
}

impl From<String> for Command {
    fn from(command: String) -> Self {
        let arguments: Vec<String> = vec![];
        Self::from((command, arguments))
    }
}
