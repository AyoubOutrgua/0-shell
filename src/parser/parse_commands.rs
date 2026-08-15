use crate::types::{CommandError, RmFlag, CpArgs, MvArgs, LsFlags};

// pub fn parse_pwd(tokens: Vec<String>) -> Result<(), CommandError> {
//     require_no_arguments(tokens, "pwd")
// }

pub fn parse_exit(mut tokens: Vec<String>) -> Result<i32, CommandError> {
    if tokens.is_empty() {
        return Ok(0);
    }
    let first_args = tokens.remove(0);
    match first_args.parse::<i64>() {
        Ok(status) => {
            if tokens.is_empty() {
                println!("exit");
                return Ok((status % 256) as i32);
            } else {
                println!("exit");
                return Err(CommandError::MultiArgs("exit: too many arguments".to_string()));
            }
        },
        Err(_) => {
            println!("exit");
            eprintln!("exit: '{}' numeric argument required", first_args);
            return Ok(2);
        }
    }
}

pub fn parse_mkdir(tokens: &[String]) -> Result<(), CommandError> {
    require_arguments(tokens, "mkdir")
}

pub fn parse_cd(tokens: &mut Vec<String>) -> Result<(), CommandError> {
    if tokens.len() > 2 {
        return Err(CommandError::MultiArgs(
            format!("cd: too many arguments")
        ));
    }
    if tokens.len() == 2 && tokens.remove(0) != "--" {
        return Err(CommandError::MultiArgs(
            format!("cd: too many arguments")
        ));
    }
    Ok(())
}

pub fn parse_rm(tokens: Vec<String>) -> Result<RmFlag, CommandError> {
    let mut has_r = false;
    let mut paths = Vec::new();

    let mut end_of_flag = false;

    for token in tokens {
        if token == "--".to_string() {
            end_of_flag = true;
            continue;
        }
        if end_of_flag {
            paths.push(token);
            continue;
        }
        if token == "-r" {
            has_r = true;
        } else if token.starts_with('-') {
            return Err(CommandError::InvalidOption(
                format!("rm: invalid option '{}'", token)
            ));
        } else {
            paths.push(token);
        }
    }

    require_arguments(&paths, "rm")?;
    Ok(RmFlag::new(has_r, paths))    
}

pub fn parse_cp(mut tokens: Vec<String>) -> Result<CpArgs, CommandError> {
    require_arguments(&tokens, "cp")?;

    require_destination(&tokens, "cp")?;

    let destination = tokens.pop().unwrap();
    let cp = CpArgs::new(tokens, destination);
    Ok(cp)
}

pub fn parse_mv(mut tokens: Vec<String>) -> Result<MvArgs, CommandError> {
    require_arguments(&tokens, "mv")?;

    require_destination(&tokens, "mv")?;

    let destination = tokens.pop().unwrap();
    let mv = MvArgs::new(tokens, destination);
    Ok(mv)
}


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

pub fn require_destination(tokens: &[String], cmd: &str) -> Result<(), CommandError> {
    if tokens.len() == 1 {
        return Err(CommandError::MissingArgument(
            format!("{}: missing destination", cmd)
        ));
    }
    Ok(())
}

pub fn parse_clear(tokens: Vec<String>) -> Result<(), CommandError> {
    require_no_arguments(tokens, "clear")
}

pub fn parse_ls(tokens: Vec<String>) -> Result<LsFlags, CommandError> {
    let mut ls = LsFlags::new(false, false, false, Vec::new());
    if tokens.is_empty() {
        return Ok(ls);
    }

    if tokens.len() == 1 && tokens.first().unwrap() == "-" {
        return Err(CommandError::InvalidOption(
            format!("ls: invalid option '-'")
        ));
    }

    let mut end_of_flag = false;

    for token in tokens {
        if token == "--".to_string() {
            end_of_flag = true;
            continue;
        }
        if end_of_flag {
            ls.path.push(token);
            continue;
        }
        if token.starts_with('-') {
            for (i, c) in token.chars().enumerate() {
                if i == 0 {
                    continue;
                }

                match c {
                    'l' => ls.l = true,
                    'a' => ls.a = true,
                    'F' => ls.f = true,
                    _ => {
                        return Err(CommandError::InvalidOption(
                            format!("ls: invalid option '-{}'", c)
                        ));
                    }
                }
                
            }
        } else {
            ls.path.push(token);
        }
    }

    Ok(ls)
}