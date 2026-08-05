use crate::helpers::{format_error};
use crate::types::{ShellState};
use std::env;

pub fn execute_cd(tokens: Vec<String>, shell_state: &mut ShellState) {
    if tokens.is_empty() {
        match std::env::var("HOME") {
            Ok(home) => execute(&home, shell_state),
            Err(_) => println!("cd: HOME not set"),
        }
        return;
    }
    if let Some(path) = tokens.first() {
        execute(path, shell_state);
    }
}

fn execute(path: &str, shell_state: &mut ShellState) {
    match std::env::set_current_dir(path) {
        Ok(_) => {
            
            match env::current_dir() {
                Ok(path) => {
                    shell_state.current_path = path.display().to_string();
                },
                Err(err) => println!("{}", format_error(&err)),
            }
        },
        Err(err) => println!("cd: '{}' {}", path, format_error(&err)),
    }
}