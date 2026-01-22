use codecrafters_shell::run;
use std::process;

fn main() {
    match run() {
        Ok(()) => process::exit(0),
        Err(CustomError) => {
            eprintln!("Error: {}", CustomError);
            process::exit(1);
        }
    };
}
