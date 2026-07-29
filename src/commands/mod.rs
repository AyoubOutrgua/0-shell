pub mod pwd;
use crate::types::{Command};
use crate::commands::pwd::{execute_pwd};

pub fn execute(cmd: Command) {
    match cmd {
        Command::Empty => return,
        Command::Pwd => execute_pwd(),
        Command::Unknown(str) => println!("command not found: {:?}", str),
        _ => todo!(),
    }
}