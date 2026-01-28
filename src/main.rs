use codecrafters_shell::{run, utilities::exit};

fn main() {
    match run() {
        Ok(()) => exit(0),
        Err(custom_error) => {
            eprintln!("Error: {}", custom_error);
            exit(1);
        }
    };
}
