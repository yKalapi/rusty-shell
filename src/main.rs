use codecrafters_shell::{run, utilities::exit};

fn main() {
    match run() {
        Ok(()) => exit(0),
        Err(CustomError) => {
            eprintln!("Error: {}", CustomError);
            exit(1);
        }
    };
}
