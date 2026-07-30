use crate::types::LsFlags;
use std::fs;
use std::os::unix::fs::PermissionsExt; 

pub fn execute(flags: &LsFlags) {
    let default_path = vec![String::from(".")];
    let targets = if flags.path.is_empty() {
        &default_path
    } else {
        &flags.path
    };

    let is_multiple = targets.len() > 1;

    for (i, target_path) in targets.iter().enumerate() {
        if is_multiple {
            println!("{}:", target_path);
        }

        match fs::read_dir(target_path) {
            Ok(entries) => {
                for entry in entries {
                    if let Ok(file) = entry {
                        let file_name = file.file_name();
                        let name_str = file_name.to_string_lossy();
                        
                        if !name_str.starts_with('.') || flags.a {
                            let mut display_name = name_str.to_string();
                            
                            if flags.f {
                                if let Ok(file_type) = file.file_type() {
                                    if file_type.is_dir() {
                                        display_name.push('/');
                                    } else if file_type.is_symlink() {
                                        display_name.push('@');
                                    } else if file_type.is_file() {
                                        if let Ok(metadata) = file.metadata() {
                                            let mode = metadata.permissions().mode();
                                            if mode & 0o111 != 0 {
                                                display_name.push('*');
                                            }
                                        }
                                    }
                                }
                            }
                            
                            println!("{}", display_name);
                        }
                    }
                }
            }
            Err(e) => {
                eprintln!("ls: cannot access '{}': {}", target_path, e);
            }
        }

        if is_multiple && i < targets.len() - 1 {
            println!();
        }
    }
}