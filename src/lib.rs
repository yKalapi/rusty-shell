mod commands;
mod errors;
pub mod utilities;

#[allow(unused_imports)]
use std::io::{self, Write};

use crate::{
    commands::Command,
    errors::CustomError,
    utilities::{exit, get_user_command, print_error, print_prompt},
};

use anyhow::{Context, Result};

pub fn run() -> Result<()> {
    loop {
        print_prompt();
        let command = get_user_command().context("Getting user command")?;

        match command {
            Command::Exit => exit(0),
            Command::NotFound(command) => {
                let error_message = CustomError::CommandNotFound(command.trim().to_string());
                print_error(error_message);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(())
}
