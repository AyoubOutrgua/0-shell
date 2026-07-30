use crate::types::{CommandError};
pub fn parse_pwd(tokens: Vec<String>) -> Result<(), CommandError> {
    if !tokens.is_empty() {
        return Err(CommandError::MultiArgs(
            "pwd: too many arguments".to_string(),
        ));
    }
    Ok(())
}

