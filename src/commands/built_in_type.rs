use crate::commands::{Command, CommandArguments, echo::echo};

pub fn built_in_type(arguments: CommandArguments) {
    let first_argument = arguments.first().cloned().unwrap_or(String::new());
    let command = Command::from(first_argument.clone());
    if matches!(command, Command::NotFound(_)) {
        echo(vec![format!("{first_argument}: not found")]);
    } else {
        echo(vec![format!("{first_argument} is a shell builtin")])
    }
}
