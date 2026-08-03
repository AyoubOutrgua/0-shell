use crate::helpers::{format_error};

pub fn execute_cd(tokens: Vec<String>) {
    if tokens.is_empty() {
        match std::env::var("HOME") {
            Ok(home) => execute(&home),
            Err(err) => println!("cd: HOME not set"),
        }
        return;
    }
    if let Some(path) = tokens.first() {
        execute(path);
    }
}

fn execute(path: &str) {
    match std::env::set_current_dir(path) {
        Ok(_) => (),
        Err(err) => println!("cd: '{}' {}", path, format_error(&err)),
    }
}