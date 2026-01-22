use anyhow::{Context, Result};
use std::fmt::Display;
#[allow(unused_imports)]
use std::io::{self, Write, stdin};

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
