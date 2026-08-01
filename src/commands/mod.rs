pub mod pwd;
pub mod echo;
pub mod exit;
pub mod mkdir;
pub mod cd;
pub mod cat;
pub mod rm;
use crate::types::{Command};
use crate::commands::pwd::{execute_pwd};
use crate::commands::echo::{execute_echo};
use crate::commands::exit::{execute_exit};
use crate::commands::mkdir::{execute_mkdir};
use crate::commands::cd::{execute_cd};
use crate::commands::cat::{execute_cat};
use crate::commands::rm::{execute_rm};

pub fn execute(cmd: Command) {
    match cmd {
        Command::Empty => return,
        Command::Pwd => execute_pwd(),
        Command::Echo(tokens) => execute_echo(tokens),
        Command::Exit => execute_exit(),
        Command::Mkdir(tokens) => execute_mkdir(tokens),
        Command::Cd(tokens) => execute_cd(tokens),
        Command::Cat(tokens) => execute_cat(tokens),
        Command::Rm(rm) => execute_rm(rm),
        Command::Unknown(str) => println!("Command '{}' not found", str),
        _ => todo!(),
    }
}