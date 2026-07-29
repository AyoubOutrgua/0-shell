use crate::types::{CommandError};
pub fn parse_pwd(tokens: &mut Vec<String>) -> Result<(), CommandError> {
    if !tokens.is_empty() {
        return Err(CommandError::MultiArgs(
            "pwd: too many arguments".to_string(),
        ));
    }
    Ok(())
}

