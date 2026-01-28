use anyhow::{Context, Result};
use std::fmt::Display;
#[allow(unused_imports)]
use std::io::{self, Write, stdin};
use std::process;

use crate::builtin_commands::Command;

pub fn get_user_input() -> Result<String> {
    let mut user_input = String::new();
    stdin()
        .read_line(&mut user_input)
        .context("Getting user input")?;
    Ok(user_input)
}

pub fn print_error(message: impl Display) {
    eprintln! {"{message}"};
}

pub fn print_prompt() {
    print!("$ ");
    std::io::stdout().flush().unwrap();
}

pub fn print_echo_message(message: impl Display) {
    println! {"{message}"};
}

pub fn get_user_command() -> Result<Command> {
    let user_input = get_user_input()?;
    let (command_input, arguments) = parse_input(user_input);
    let command = match command_input {
        Some(cmd) => Command::from((cmd, arguments)),
        None => Command::NotFound(String::new()),
    };
    Ok(command)
}

pub fn exit(code: i32) {
    process::exit(code);
}

pub fn parse_input(user_input: String) -> (Option<String>, Vec<String>) {
    let parts: Vec<String> = user_input.split_whitespace().map(String::from).collect();

    let command_input = parts.first().cloned();
    let arguments = parts.iter().skip(1).cloned().collect();

    (command_input, arguments)
}
