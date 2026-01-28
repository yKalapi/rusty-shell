mod commands;

mod errors;
pub mod utilities;

use std::fmt::Arguments;
#[allow(unused_imports)]
use std::io::{self, Write};

use crate::{
    commands::{Command, built_in_type::built_in_type, echo::echo},
    errors::CustomError,
    utilities::{get_user_command, print_error, print_prompt},
};

use anyhow::{Context, Result};

pub fn run() -> Result<()> {
    loop {
        print_prompt();
        let command = get_user_command().context("Getting user command")?;

        match command {
            Command::Echo(arguments) => echo(arguments),
            Command::Exit => break,
            Command::Type(arguments) => built_in_type(arguments),
            Command::NotFound(command) => {
                let error_message = CustomError::CommandNotFound(command.trim().to_string());
                print_error(error_message);
            }
        }
    }
    Ok(())
}
