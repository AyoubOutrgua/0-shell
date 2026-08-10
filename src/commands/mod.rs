pub mod pwd;
pub mod echo;
pub mod exit;
pub mod mkdir;
pub mod cd;
pub mod cat;
pub mod rm;
pub mod cp;
pub mod mv;
pub mod clear;
pub mod ls;
use crate::types::{Command, ShellState};
use crate::commands::pwd::{execute_pwd};
use crate::commands::echo::{execute_echo};
use crate::commands::exit::{execute_exit};
use crate::commands::mkdir::{execute_mkdir};
use crate::commands::cd::{execute_cd};
use crate::commands::cat::{execute_cat};
use crate::commands::rm::{execute_rm};
use crate::commands::cp::{execute_cp};
use crate::commands::mv::{execute_mv};
use crate::commands::clear::{execute_clear};
use crate::commands::ls::{execute_ls};

pub fn execute(cmd: Command, shell_state: &mut ShellState) {
    match cmd {
        Command::Pwd => execute_pwd(shell_state),
        Command::Echo(tokens) => execute_echo(tokens),
        Command::Exit(status) => execute_exit(status),
        Command::Mkdir(tokens) => execute_mkdir(tokens),
        Command::Cd(tokens) => execute_cd(tokens, shell_state),
        Command::Cat(tokens) => execute_cat(tokens),
        Command::Rm(rm) => execute_rm(rm),
        Command::Cp(cp) => execute_cp(cp),
        Command::Mv(mv) => execute_mv(mv),
        Command::Clear => execute_clear(),
        Command::Ls(ls) => execute_ls(&ls),
        Command::Unknown(cmd) => println!("command '{}' not found", cmd),
        _ => return,
    }
}
