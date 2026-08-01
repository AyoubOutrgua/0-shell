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

    let mut errors = Vec::new();
    let mut valid_targets = Vec::new();

    for target in targets {
        match fs::metadata(target) {
            Ok(_) => valid_targets.push(target),
            Err(e) => errors.push((target, e)),
        }
    }

    valid_targets.sort();

    for (target, e) in errors {
        let err_str = e.to_string();
        let clean_err = err_str.split(" (os error").next().unwrap_or(&err_str);
        eprintln!("ls: cannot access '{}': {}", target, clean_err);
    }

    let is_multiple = targets.len() > 1;

    for (i, target_path) in valid_targets.iter().enumerate() {
        if is_multiple {
            println!("{}:", target_path);
        }

        if let Ok(entries) = fs::read_dir(target_path) {
            let mut display_names = Vec::new();

            if flags.a {
                let mut dot = String::from(".");
                let mut dotdot = String::from("..");
                if flags.f {
                    dot.push('/');
                    dotdot.push('/');
                }
                display_names.push(dot);
                display_names.push(dotdot);
            }

            for entry in entries {
                if let Ok(file) = entry {
                    let name_str = file.file_name().to_string_lossy().to_string();
                    
                    if !name_str.starts_with('.') || flags.a {
                        let mut display_name = name_str;
                        
                        if flags.f {
                            if let Ok(file_type) = file.file_type() {
                                if file_type.is_dir() {
                                    display_name.push('/');
                                } else if file_type.is_symlink() {
                                    display_name.push('@');
                                } else if file_type.is_file() {
                                    if let Ok(metadata) = file.metadata() {
                                        if metadata.permissions().mode() & 0o111 != 0 {
                                            display_name.push('*');
                                        }
                                    }
                                }
                            }
                        }
                        display_names.push(display_name);
                    }
                }
            }

            display_names.sort_by(|a, b| {
                let normalize = |s: &String| {
                    if s == "." || s == "./" { return (0, String::new()); }
                    if s == ".." || s == "../" { return (1, String::new()); }
                    
                    let stripped = if s.starts_with('.') && s.len() > 1 {
                        &s[1..]
                    } else {
                        s
                    };
                    (2, stripped.to_lowercase())
                };

                let norm_a = normalize(a);
                let norm_b = normalize(b);

                let cmp = norm_a.cmp(&norm_b);
                if cmp == std::cmp::Ordering::Equal {
                    a.cmp(b)
                } else {
                    cmp
                }
            });

            for name in display_names {
                print!("{}  ", name);
            }
            println!();
        }

        if is_multiple && i < valid_targets.len() - 1 {
            println!();
        }
    }
}

pub fn format_permissions(mode: u32) -> String {
    let masks = [
        (0o0400, 'r'), (0o0200, 'w'), (0o0100, 'x'), 
        (0o0040, 'r'), (0o0020, 'w'), (0o0010, 'x'), 
        (0o0004, 'r'), (0o0002, 'w'), (0o0001, 'x'), 
    ];

    masks.iter()
        .map(|&(mask, c)| if mode & mask != 0 { c } else { '-' })
        .collect()
}