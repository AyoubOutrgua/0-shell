use crate::types::LsFlags;
use std::fs::{self, Metadata};
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::Path;
use users::{get_group_by_gid, get_user_by_uid};
use std::time::{SystemTime, Duration};
use chrono::{DateTime, Local};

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

pub fn format_permissions(mode: u32, file_path: &Path) -> String {
    let file_type = match mode & 0o170000 {
        0o040000 => 'd',
        0o120000 => 'l',
        0o020000 => 'c',
        0o060000 => 'b',
        0o010000 => 'p',
        0o140000 => 's',
        _ => '-',
    }; 

    let masks = [
        (0o0400, 'r'), (0o0200, 'w'), (0o0100, 'x'), 
        (0o0040, 'r'), (0o0020, 'w'), (0o0010, 'x'), 
        (0o0004, 'r'), (0o0002, 'w'), (0o0001, 'x'), 
    ];

    let mut perms: Vec<char> = masks.iter()
        .map(|&(mask, c)| if mode & mask != 0 { c } else { '-' })
        .collect();

    if mode & 0o4000 != 0 {
        perms[2] = if perms[2] == 'x' { 's' } else { 'S' };
    }
    if mode & 0o2000 != 0 {
        perms[5] = if perms[5] == 'x' { 's' } else { 'S' };
    }
    if mode & 0o1000 != 0 {
        perms[8] = if perms[8] == 'x' { 't' } else { 'T' };
    }
    
    let mut perms_str: String = perms.into_iter().collect();

    let has_xattr = xattr::list(file_path)
        .map(|mut i| i.next().is_some())
        .unwrap_or(false);

    if has_xattr {
        perms_str.push('+');
    } else {
        perms_str.push(' ');
    }
    
    format!("{}{}", file_type, perms_str)
}

pub fn get_user_and_group(metadata: &Metadata) -> (String, String) {
    let uid = metadata.uid();
    let user = get_user_by_uid(uid)
        .map(|u| u.name().to_string_lossy().to_string())
        .unwrap_or_else(|| uid.to_string());
    
    let gid = metadata.gid();
    let group = get_group_by_gid(gid)
        .map(|g| g.name().to_string_lossy().to_string())
        .unwrap_or_else(|| gid.to_string());
    
    (user, group)
}


pub fn format_file_date(modified_time: SystemTime) -> String {
    let current_time = SystemTime::now();
    let local_datetime: DateTime<Local> = modified_time.into();
    let six_months_duration = Duration::from_secs(180 * 24 * 60 * 60);

    let is_older_than_six_months_or_future = match current_time.duration_since(modified_time) {
        Ok(elapsed_duration) => elapsed_duration > six_months_duration,
        Err(_) => true,
    };

    if is_older_than_six_months_or_future {
        local_datetime.format("%b %e  %Y").to_string()
    } else {
        local_datetime.format("%b %e %H:%M").to_string()
    }
}

pub fn format_size(metadata: &Metadata) -> String {
    let mode = metadata.permissions().mode();
    let file_type = mode & 0o170000;
    if file_type == 0o20000 || file_type == 0o60000 {
        let rdev = metadata.rdev();
        let major = (rdev >> 8) & 255;
        let minor = redev & 255;
        format!("{}, {}", major, minor)
    } else {
        metadata.len().to_String();
    }
}