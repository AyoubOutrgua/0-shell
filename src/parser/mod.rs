pub mod parse_commands;
use crate::types::{ParseState, Command, CommandError, RmFlag, CpArgs, MvArgs, LsFlags, ShellState};
use crate::commands::{execute};
use crate::parser::parse_commands::{parse_exit, parse_mkdir, parse_cd, parse_rm, parse_cp, parse_mv, parse_clear, parse_ls};

pub fn handle_input(str: &mut String, shell_state: &mut ShellState) -> ParseState {
    if str.trim().is_empty() {
        return ParseState::Complete;
    }
    let mut tokens: Vec<String> = Vec::new();
    let mut escaped = false;
    let mut in_single_quotes = false;
    let mut in_duble_quotes = false;
    let mut current_word = String::new();
    let mut comment = false;
    for c in str.trim().chars() {
        if comment {
            continue;
        }
        if escaped {
            if in_duble_quotes {
                match c {
                    '"' | '\\' | '$' | '`' => current_word.push(c),
                    _ => {
                        current_word.push('\\');
                        current_word.push(c);
                    }
                }
            } else {
                current_word.push(c);
            }

            escaped = false;
        } else if c == '\\' && !in_single_quotes {
            escaped = true;
        } else if c == '#' && !in_duble_quotes && !in_single_quotes{
            comment = true;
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
    if escaped {
        return ParseState::IncomplateLineContinuation;
    }
    if in_single_quotes || in_duble_quotes {
        return ParseState::IncomplateQuotes;
    }
    
    match parse_command(tokens) {
        Ok(cmd) => execute(cmd, shell_state),
        Err(err) => eprintln!("{}", err),
    }
    ParseState::Complete
}

pub fn parse_command(mut tokens: Vec<String>) -> Result<Command, CommandError> {
    if tokens.is_empty() {
        return Ok(Command::Empty);
    }
    let first_args = tokens.remove(0);
    let command = match first_args.as_str() {
        "echo" => {
            Ok(Command::Echo(tokens))
        },
        "cd" => {
            parse_cd(&mut tokens)?;
            Ok(Command::Cd(tokens))
        },
        "ls" => {
            let ls: LsFlags = parse_ls(tokens)?;
            Ok(Command::Ls(ls))
        },
        "pwd" => {
            // parse_pwd(tokens)?;
            Ok(Command::Pwd)
        },
        "cat" => {
            Ok(Command::Cat(tokens))
        },
        "rm" => {
            let rm: RmFlag = parse_rm(tokens)?;
            Ok(Command::Rm(rm))
        },
        "cp" => {
            let cp: CpArgs = parse_cp(tokens)?;
            Ok(Command::Cp(cp))
        },
        "mv" => {
            let mv: MvArgs = parse_mv(tokens)?;
            Ok(Command::Mv(mv))
        },
        "mkdir" => {
            parse_mkdir(&tokens)?;
            Ok(Command::Mkdir(tokens))
        },
        "exit" => {
            match parse_exit(tokens) {
                Ok(status) => Ok(Command::Exit(status)),
                Err(err) => Err(err),
            }            
        },
        "clear" => {
            parse_clear(tokens)?;
            Ok(Command::Clear)
        },
        _ => {
            Ok(Command::Unknown(first_args))
        },
    };
    command
}