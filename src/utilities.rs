use anyhow::{Context, Result};
use std::fmt::Display;
#[allow(unused_imports)]
use std::io::{self, Write, stdin};
use std::process;

use crate::commands::Command;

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

pub fn get_user_command() -> Result<Command> {
    let user_input = get_user_input()?;
    let command = Command::from(user_input);
    Ok(command)
}

pub fn exit(code: i32) {
    process::exit(code);
}
