use crate::helpers::{format_error};

pub fn execute_mkdir(tokens: Vec<String>) {
    for token in tokens {
        match std::fs::create_dir(&token) {
            Ok(_) => (),
            Err(err) => eprintln!("mkdir: '{}' {}", token, format_error(&err)),
        };
    }
}