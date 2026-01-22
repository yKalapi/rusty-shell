mod commands;
mod errors;
mod utilities;

#[allow(unused_imports)]
use std::io::{self, Write};
use std::process;

use crate::{
    commands::Command,
    errors::CustomError,
    utilities::{get_user_input, print_error},
};

use anyhow::Result;

pub fn run() -> Result<()> {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let user_input = get_user_input()?;
        let command = Command::from(user_input);

        match command {
            Command::Exit => process::exit(0),
            Command::NotFound(command) => {
                let error_message = CustomError::CommandNotFound(command.trim().to_string());
                print_error(error_message);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(())
}
