use std::io::{self, Write};

pub fn execute_clear() {
    print!("\x1B[2J\x1B[3J\x1B[H");
    if let Err(err) = io::stdout().flush() {
        eprintln!("Error writing to stdout: {}", err);
    }
}