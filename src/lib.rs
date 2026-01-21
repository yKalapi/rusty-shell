mod utilities;
use crate::utilities::get_user_input;
use anyhow::Result;
#[allow(unused_imports)]
use std::io::{self, Write};

pub fn run() -> Result<()> {
    print!("$ ");
    io::stdout().flush().unwrap();
    let user_input = get_user_input()?;
    println!("command not found: ${user_input}");
    Ok(())
}
