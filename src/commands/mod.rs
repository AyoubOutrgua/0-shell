pub mod pwd;
pub mod echo;
use crate::types::{Command};
use crate::commands::pwd::{execute_pwd};
use crate::commands::echo::{execute_echo};

pub fn execute(cmd: Command) {
    match cmd {
        Command::Empty => return,
        Command::Pwd => execute_pwd(),
        Command::Echo(tokens) => execute_echo(tokens),
        Command::Unknown(str) => println!("Command '{}' not found", str),
        _ => todo!(),
    }
}