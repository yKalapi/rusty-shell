use crate::builtin_commands::{Command, CommandArguments, echo::echo};
use pathsearch::find_executable_in_path;

pub fn builtin_type(arguments: CommandArguments) {
    let first_argument = arguments.first().cloned().unwrap_or(String::new());
    let command = Command::from(first_argument.clone());
    if matches!(command, Command::NotFound(_)) {
        if let Some(path) = find_executable_in_path(&first_argument) {
            echo(vec![format!("{first_argument} is {}", path.display())]);
        } else {
            echo(vec![format!("{first_argument}: not found")]);
        }
    } else {
        echo(vec![format!("{first_argument} is a shell builtin")])
    }
}
