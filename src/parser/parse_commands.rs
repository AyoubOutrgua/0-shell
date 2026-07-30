use crate::types::{CommandError};
pub fn require_no_arguments(tokens: Vec<String>, cmd: &str) -> Result<(), CommandError> {
    if !tokens.is_empty() {
        return Err(CommandError::MultiArgs(
            format!("{}: too many arguments", cmd)
        ));
    }
    Ok(())
}

pub fn require_arguments(tokens: &[String], cmd: &str) -> Result<(), CommandError> {
    if tokens.is_empty() {
        return Err(CommandError::MissingArgument(
            format!("{}: missing operand", cmd)
        ));
    }
    Ok(())
}


pub fn parse_pwd(tokens: Vec<String>) -> Result<(), CommandError> {
    require_no_arguments(tokens, "pwd")
}

pub fn parse_exit(tokens: Vec<String>) -> Result<(), CommandError> {
    require_no_arguments(tokens, "exit")
}

pub fn parse_mkdir(tokens: &[String]) -> Result<(), CommandError> {
    require_arguments(tokens, "mkdir")
}

pub fn parse_cd(tokens: &[String]) -> Result<(), CommandError> {
    if tokens.len() > 1 {
        return Err(CommandError::MultiArgs(
            format!("cd: too many arguments")
        ));
    }
    Ok(())
}