pub mod pwd;
pub mod echo;
pub mod exit;
use crate::types::{Command};
use crate::commands::pwd::{execute_pwd};
use crate::commands::echo::{execute_echo};
use crate::commands::exit::{execute_exit};

pub fn execute(cmd: Command) {
    match cmd {
        Command::Empty => return,
        Command::Pwd => execute_pwd(),
        Command::Echo(tokens) => execute_echo(tokens),
        Command::Exit => execute_exit(),
        Command::Unknown(str) => println!("Command '{}' not found", str),
        _ => todo!(),
    }
}