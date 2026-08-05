use crate::types::LsFlags;
use chrono::{DateTime, Local};
use std::fs::{self, Metadata};
use std::os::unix::fs::{MetadataExt, PermissionsExt, FileTypeExt};
use std::path::Path;
use std::time::{Duration, SystemTime};
use users::{get_group_by_gid, get_user_by_uid};

struct FileEntry {
    name_for_sort: String,
    display_name: String,
    perms: String,
    links: String,
    user: String,
    group: String,
    size: String,
    date: String,
    sym_suffix: String,
}

pub fn execute_ls(flags: &LsFlags) {
    let default_path = vec![String::from(".")];
    let targets = if flags.path.is_empty() {
        &default_path
    } else {
        &flags.path
    };

    let mut errors = Vec::new();
    let mut files = Vec::new(); 
    let mut dirs = Vec::new();  

    for target in targets {
        match fs::symlink_metadata(target) {
            Ok(metadata) => {
                if metadata.is_dir() {
                    dirs.push(target);
                } else {
                    files.push((target, metadata));
                }
            }
            Err(e) => errors.push((target, e)),
        }
    }

    files.sort_by(|a, b| a.0.cmp(&b.0));
    dirs.sort();

    for (target, e) in errors {
        let err_str = e.to_string();
        let clean_err = err_str.split(" (os error").next().unwrap_or(&err_str);
        eprintln!("ls: cannot access '{}': {}", target, clean_err);
    }

    let is_multiple = targets.len() > 1;
    let mut printed_files = false;

    if !files.is_empty() {
        let mut file_entries = Vec::new();

        for (target_path, metadata) in files {
            let name_str = target_path.to_string();
            let mut display_name = name_str.clone();
            let full_path = Path::new(target_path);
            
            let mut perms = String::new();
            let mut links = String::new();
            let mut user = String::new();
            let mut group = String::new();
            let mut size = String::new();
            let mut date = String::new();
            let mut sym_suffix = String::new();

            if flags.f {
                let file_type = metadata.file_type();
                if file_type.is_symlink() {
                    if !flags.l { display_name.push('@'); }
                } else if file_type.is_fifo() {
                    display_name.push('|');
                } else if file_type.is_socket() {
                    display_name.push('=');
                } else if metadata.permissions().mode() & 0o111 != 0 {
                    display_name.push('*');
                }
            }

            if flags.l {
                perms = format_permissions(metadata.permissions().mode(), &full_path);
                links = get_links_count(&metadata);
                let (u, g) = get_user_and_group(&metadata);
                user = u;
                group = g;
                size = format_size(&metadata);
                date = format_file_date(metadata.modified().unwrap_or(SystemTime::now()));
                
                if metadata.file_type().is_symlink() {
                    if let Some(target) = get_symlink_target(&full_path) {
                        sym_suffix = format!(" -> {}", target);
                    }
                }
            }

            file_entries.push(FileEntry {
                name_for_sort: name_str,
                display_name,
                perms, links, user, group, size, date, sym_suffix,
            });
        }

        file_entries.sort_by(|a, b| {
            let clean_key = |s: &str| -> String {
                s.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase()
            };
            let cmp = clean_key(&a.name_for_sort).cmp(&clean_key(&b.name_for_sort));
            if cmp == std::cmp::Ordering::Equal {
                a.name_for_sort.cmp(&b.name_for_sort)
            } else { cmp }
        });

        if flags.l {
            let mut max_links = 0; 
            let mut max_user = 0;
            let mut max_group = 0;
            let mut max_size = 0;
            for entry in &file_entries {
                if entry.links.len() > max_links { max_links = entry.links.len(); }
                if entry.user.len() > max_user { max_user = entry.user.len(); }
                if entry.group.len() > max_group { max_group = entry.group.len(); }
                if entry.size.len() > max_size { max_size = entry.size.len(); }
            }
            for entry in file_entries {
                println!("{} {:>w_links$} {:<w_user$} {:<w_group$} {:>w_size$} {} {}{}",
                    entry.perms, entry.links, entry.user, entry.group, entry.size, entry.date, entry.display_name, entry.sym_suffix,
                    w_links = max_links, w_user = max_user, w_group = max_group, w_size = max_size
                );
            }
        } else {
            let mut max_name_len = 0;
            for entry in &file_entries {
                 if entry.display_name.len() > max_name_len {
                     max_name_len = entry.display_name.len(); 
                    } 
                }
            let term_width = 80;
            let col_width = max_name_len + 2; 
            let cols = if term_width / col_width > 0 { 
                term_width / col_width 
            } else { 1 };
            for (index, entry) in file_entries.iter().enumerate() {
                print!("{:<width$}", entry.display_name, width = col_width);
                if (index + 1) % cols == 0 {
                     println!(); 
                    }
            }
            if file_entries.len() % cols != 0 {
                 println!(); 
                }
        }
        printed_files = true;
    }

    for (i, target_path) in dirs.iter().enumerate() {
        if printed_files || (is_multiple && i > 0) {
            println!();
        }
        
        if is_multiple {
            println!("{}:", target_path);
        }

        if let Ok(entries) = fs::read_dir(target_path) {
            let mut file_entries = Vec::new();
            let mut total_blocks = 0;

            if flags.a {
                let paths_to_check = [(".", String::from(".")), ("..", String::from(".."))];
                for (rel_path, name_str) in paths_to_check {
                    let full_path = Path::new(target_path).join(rel_path);
                    let mut display_name = name_str.clone();
                    
                    let mut perms = String::new();
                    let mut links = String::new();
                    let mut user = String::new();
                    let mut group = String::new();
                    let mut size = String::new();
                    let mut date = String::new();
                    let mut sym_suffix = String::new();

                    if let Ok(metadata) = fs::symlink_metadata(&full_path) {
                        if flags.f {
                                let file_type = metadata.file_type();
                                
                                if metadata.is_dir() {
                                    display_name.push('/');
                                } else if file_type.is_symlink() {
                                    if !flags.l {
                                        display_name.push('@');
                                    }
                                } else if file_type.is_fifo() {
                                    display_name.push('|');
                                } else if file_type.is_socket() {
                                    display_name.push('=');
                                } else if metadata.permissions().mode() & 0o111 != 0 {
                                    display_name.push('*');
                                }
                        }

                        if flags.l {
                            perms = format_permissions(metadata.permissions().mode(), &full_path);
                            links = get_links_count(&metadata);
                            let (u, g) = get_user_and_group(&metadata);
                            user = u;
                            group = g;
                            size = format_size(&metadata);
                            date = format_file_date(metadata.modified().unwrap_or(SystemTime::now()));
                            
                            if metadata.file_type().is_symlink() {
                                if let Some(target) = get_symlink_target(&full_path) {
                                    sym_suffix = format!(" -> {}", target);
                                }
                            }
                            
                            total_blocks += get_blocks(&metadata);
                        }
                    }

                    file_entries.push(FileEntry {
                        name_for_sort: name_str,
                        display_name,
                        perms, links, user, group, size, date, sym_suffix,
                    });
                }
            }

            for entry in entries {
                if let Ok(file) = entry {
                    let name_str = file.file_name().to_string_lossy().to_string();
                    
                    if !name_str.starts_with('.') || flags.a {
                        let mut display_name = name_str.clone();
                        let full_path = file.path();
                        
                        let mut perms = String::new();
                        let mut links = String::new();
                        let mut user = String::new();
                        let mut group = String::new();
                        let mut size = String::new();
                        let mut date = String::new();
                        let mut sym_suffix = String::new();
                        
                        if let Ok(metadata) = fs::symlink_metadata(&full_path) {
                            if flags.f {
                                let file_type = metadata.file_type();
                                
                                if metadata.is_dir() {
                                    display_name.push('/');
                                } else if file_type.is_symlink() {
                                    if !flags.l { display_name.push('@'); }
                                } else if file_type.is_fifo() {
                                    display_name.push('|');
                                } else if file_type.is_socket() {
                                    display_name.push('=');
                                } else if metadata.permissions().mode() & 0o111 != 0 {
                                    display_name.push('*');
                                }
                            }

                            if flags.l {
                                perms = format_permissions(metadata.permissions().mode(), &full_path);
                                links = get_links_count(&metadata);
                                let (u, g) = get_user_and_group(&metadata);
                                user = u;
                                group = g;
                                size = format_size(&metadata);
                                date = format_file_date(metadata.modified().unwrap_or(SystemTime::now()));
                                
                                if metadata.file_type().is_symlink() {
                                    if let Some(target) = get_symlink_target(&full_path) {
                                        sym_suffix = format!(" -> {}", target);
                                    }
                                }
                                
                                total_blocks += get_blocks(&metadata);
                            }
                        }

                        file_entries.push(FileEntry {
                            name_for_sort: name_str,
                            display_name,
                            perms, links, user, group, size, date, sym_suffix,
                        });
                    }
                }
            }

            file_entries.sort_by(|a, b| {
                let rank = |s: &str| {
                    if s == "." { 0 }
                    else if s == ".." { 1 }
                    else { 2 }
                };
                let rank_a = rank(&a.name_for_sort);
                let rank_b = rank(&b.name_for_sort);

                if rank_a != rank_b {
                    return rank_a.cmp(&rank_b);
                }
                let clean_key = |s: &str| -> String {
                    s.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase()
                };
                let key_a = clean_key(&a.name_for_sort);
                let key_b = clean_key(&b.name_for_sort);
                let cmp = key_a.cmp(&key_b);

                if cmp == std::cmp::Ordering::Equal {
                    a.name_for_sort.cmp(&b.name_for_sort)
                } else {
                    cmp
                }
            });

            if flags.l {
                if !file_entries.is_empty() {
                    println!("total {}", total_blocks);
                }

                let mut max_links = 0;
                let mut max_user = 0;
                let mut max_group = 0;
                let mut max_size = 0;
                for entry in &file_entries {
                    if entry.links.len() > max_links { max_links = entry.links.len(); }
                    if entry.user.len() > max_user { max_user = entry.user.len(); }
                    if entry.group.len() > max_group { max_group = entry.group.len(); }
                    if entry.size.len() > max_size { max_size = entry.size.len(); }
                }
                for entry in file_entries {
                    println!("{} {:>w_links$} {:<w_user$} {:<w_group$} {:>w_size$} {} {}{}",
                        entry.perms, entry.links, entry.user, entry.group, entry.size, entry.date, entry.display_name, entry.sym_suffix,
                        w_links = max_links, w_user = max_user, w_group = max_group, w_size = max_size
                    );
                }
            } else {
                let mut max_name_len = 0;
                for entry in &file_entries {
                    if entry.display_name.len() > max_name_len { max_name_len = entry.display_name.len(); }
                }
                let term_width = 80; let col_width = max_name_len + 2; 
                let cols = if term_width / col_width > 0 { term_width / col_width } else { 1 };
                for (index, entry) in file_entries.iter().enumerate() {
                    print!("{:<width$}", entry.display_name, width = col_width);
                    if (index + 1) % cols == 0 { println!(); }
                }
                if file_entries.len() % cols != 0 { println!(); }
            }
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
    // we add this line for just have differnt time with gmt and gmt+1
    let local_datetime = local_datetime + Duration::from_hours(1);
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
    if file_type == 0o020000 || file_type == 0o060000 {
        let rdev = metadata.rdev();
        let major = ((rdev >> 8) & 0xfff) | ((rdev >> 32) & 0xfffff000);
        let minor = (rdev & 0xff) | ((rdev >> 12) & 0xffffff00);
        
        format!("{:>3}, {:>3}", major, minor)
    } else {
        metadata.len().to_string()
    }
}

pub fn get_links_count(metadata: &Metadata) -> String {
    metadata.nlink().to_string()
}

pub fn get_symlink_target(file_path: &Path) -> Option<String> {
    if let Ok(target) = fs::read_link(file_path) {
        Some(target.to_string_lossy().to_string())
    } else {
        None
    }
}

pub fn get_blocks(metadata: &Metadata) -> u64 {
    metadata.blocks() / 2 
}