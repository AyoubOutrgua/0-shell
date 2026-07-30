pub mod pwd;
pub mod echo;
pub mod exit;
pub mod mkdir;
use crate::types::{Command};
use crate::commands::pwd::{execute_pwd};
use crate::commands::echo::{execute_echo};
use crate::commands::exit::{execute_exit};
use crate::commands::mkdir::{execute_mkdir};

pub fn execute(cmd: Command) {
    match cmd {
        Command::Empty => return,
        Command::Pwd => execute_pwd(),
        Command::Echo(tokens) => execute_echo(tokens),
        Command::Exit => execute_exit(),
        Command::Mkdir(tokens) => execute_mkdir(tokens),
        Command::Unknown(str) => println!("Command '{}' not found", str),
        _ => todo!(),
    }
}