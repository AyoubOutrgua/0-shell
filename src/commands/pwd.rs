use crate::types::{ShellState};

pub fn execute_pwd(shell_state: &ShellState) {
    println!("{}",shell_state.current_path);
}