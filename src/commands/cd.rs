use crate::helpers::{format_error};
use crate::types::{ShellState};
use std::env;

pub fn execute_cd(tokens: Vec<String>, shell_state: &mut ShellState) {
    if tokens.is_empty() {
        if let Ok(home) = get_home() {
            execute(&home, shell_state);
        }
        return;
    }
    
    if let Some(path) = tokens.first() {
        if path == "-" {
            let old_path = shell_state.old_path.clone();
            execute(&old_path, shell_state);
            println!("{}",old_path);
            return;
        }
        if path == "~" || path == "--" {
            if let Ok(home) = get_home() {
                execute(&home, shell_state);
            }
            return;
        } else if let Some(rest) = path.strip_prefix("~/") {
            if let Ok(home) = get_home() {
                let new_path = format!("{}/{}", home, rest);
                execute(&new_path, shell_state);
            }
            return;
        } else if path == "$HOME" {
            if let Ok(home) = get_home() {
                execute(&home, shell_state);
            }
            return;
        } else if let Some(rest) = path.strip_prefix("$HOME/") {
            if let Ok(home) = get_home() {
                let new_path = format!("{}/{}", home, rest);
                execute(&new_path, shell_state);
            }
            return;
        }

        execute(path, shell_state);
    }
}

fn execute(path: &str, shell_state: &mut ShellState) {
    match std::env::set_current_dir(path) {
        Ok(_) => {
            
            match env::current_dir() {
                Ok(path) => {
                    shell_state.old_path = shell_state.current_path.clone();
                    shell_state.current_path = path.display().to_string();
                },
                Err(err) => println!("{}", format_error(&err)),
            }
        },
        Err(err) => println!("cd: '{}' {}", path, format_error(&err)),
    }
}

fn get_home() -> Result<String, ()> {
    match std::env::var("HOME") {
        Ok(home) => Ok(home),
        Err(_) => {
            println!("cd: HOME not set");
            Err(())
        }
    }
}