use crate::types::{CommandError};
pub fn parse_pwd(tokens: Vec<String>) -> Result<(), CommandError> {
    if !tokens.is_empty() {
        return Err(CommandError::MultiArgs(
            "pwd: too many arguments".to_string(),
        ));
    }
    Ok(())
}

pub fn parse_exit(tokens: Vec<String>) -> Result<(), CommandError> {
    if !tokens.is_empty() {
        return Err(CommandError::MultiArgs(
            "exit: too many arguments".to_string(),
        ));
    }
    Ok(())
}