mod errors;
mod utilities;

#[allow(unused_imports)]
use std::io::{self, Write};

use crate::{
    errors::CustomError,
    utilities::{get_user_input, print_error},
};

use anyhow::Result;

pub fn run() -> Result<()> {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let user_input = get_user_input()?;
        let error_message = CustomError::CommandNotFound(user_input.trim().to_string());

        print_error(error_message);
    }
    #[allow(unreachable_code)]
    Ok(())
}
