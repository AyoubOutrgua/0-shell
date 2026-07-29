use crate::types::ParseState;

pub fn parse_input(str: &mut String) -> ParseState {
    if str.trim().is_empty() {
        println!("Is Empty");
        return ParseState::Complete;
    }
    let mut tokens: Vec<String> = Vec::new();
    let mut escaped = false;
    let mut in_single_quotes = false;
    let mut in_duble_quotes = false;
    let mut current_word = String::new();
    for c in str.trim().chars() {
        if escaped {
            current_word.push(c);
            escaped = false;
        } else if c == '\\' && !in_single_quotes {
            escaped = true;
        } else if in_duble_quotes && c == '\"'{
            in_duble_quotes = false;
        } else if c == '\"' && !in_single_quotes {
            in_duble_quotes = true;
        } else if in_single_quotes && c == '\'' {
            in_single_quotes = false;
        } else if c == '\'' && !in_duble_quotes {
            in_single_quotes = true;
        } else if c == ' ' {
            if in_duble_quotes || in_single_quotes {
                current_word.push(c)
            } else {
                if !current_word.is_empty() {
                    tokens.push(current_word.clone());
                    current_word.clear();
                }
            }
        } else {
            current_word.push(c)
        }
    }
    if !current_word.is_empty() {
        tokens.push(current_word.clone());
    }
    if in_single_quotes || in_duble_quotes {
        return ParseState::IncomplateQuotes;
    }
    if escaped {
        return ParseState::IncomplateLineContinuation;
    }
    println!("======================================");
    println!("{:?}",tokens);
    println!("======================================");
    ParseState::Complete
}