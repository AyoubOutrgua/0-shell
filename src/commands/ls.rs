use crate::types::LsFlags;
use std::fs::{self, Metadata};
use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};
use std::path::Path;
use users::{get_group_by_gid, get_user_by_uid};
use std::time::{Duration, SystemTime};
use jiff::{Timestamp, tz::TimeZone};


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
    let mut expanded_paths = Vec::new();
    for p in &flags.path {
        if p == "~" {
            if let Ok(home) = std::env::var("HOME") {
                expanded_paths.push(home);
            } else {
                expanded_paths.push(p.clone());
            }
        } else {
            expanded_paths.push(p.clone());
        }
    }
    let targets = if expanded_paths.is_empty() {
        &default_path
    } else {
        &expanded_paths
    };
    let mut errors = Vec::new();
    let mut files = Vec::new();
    let mut dirs = Vec::new();

    for target in targets {
        match fs::symlink_metadata(target) {
            Ok(syml_meta) => {
                let mut is_directory = syml_meta.is_dir();

                if syml_meta.file_type().is_symlink() && !flags.l && !flags.f {
                    if let Ok(target_meta) = fs::metadata(target) {
                        if target_meta.is_dir() {
                            is_directory = true;
                        }
                    }
                }
                if is_directory {
                    dirs.push(target);
                } else {
                    files.push((target, syml_meta));
                }
            }
            Err(e) => errors.push((target, e)),
        }
    }
    files.sort_by(|a, b| compare_names(&a.0, &b.0));
    dirs.sort_by(|a, b| compare_names(a, b));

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
            let (entry, _) = build_file_entry(Path::new(target_path), target_path.to_string(), &metadata, flags);
            file_entries.push(entry);
        }
        
        sort_entries(&mut file_entries);
        print_entries(&file_entries, flags, None);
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
                    
                    match fs::symlink_metadata(&full_path) {
                        Ok(metadata) => {
                            let (entry, blocks) = build_file_entry(&full_path, name_str, &metadata, flags);
                            file_entries.push(entry);
                            total_blocks += blocks;
                        }
                        Err(e) => {
                            let err_str = e.to_string();
                            let clean_err = err_str.split(" (os error").next().unwrap_or(&err_str);
                            eprintln!("ls: cannot access '{}': {}", full_path.display(), clean_err);
                            
                            let mut display = quote_if_needed(&name_str);
                            if flags.f {
                                display.push('/');
                            }

                            file_entries.push(FileEntry {
                                name_for_sort: name_str.clone(),
                                display_name: display,
                                perms: if flags.l { String::from("d?????????") } else { String::new() },
                                links: if flags.l { String::from("?") } else { String::new() },
                                user: if flags.l { String::from("?") } else { String::new() },
                                group: if flags.l { String::from("?") } else { String::new() },
                                size: if flags.l { String::from("?") } else { String::new() },
                                date: if flags.l { String::from("?") } else { String::new() },
                                sym_suffix: String::new(),
                            });
                        }
                    }
                }
            }

            for entry in entries.flatten() {
                let name_str = entry.file_name().to_string_lossy().to_string();
                if !name_str.starts_with('.') || flags.a {
                    let full_path = entry.path();
                    
                    match fs::symlink_metadata(&full_path) {
                        Ok(metadata) => {
                            let (entry, blocks) = build_file_entry(&full_path, name_str, &metadata, flags);
                            file_entries.push(entry);
                            total_blocks += blocks;
                        }
                        Err(e) => {
                            let err_str = e.to_string();
                            let clean_err = err_str.split(" (os error").next().unwrap_or(&err_str);
                            eprintln!("ls: cannot access '{}': {}", full_path.display(), clean_err);
                            
                            file_entries.push(FileEntry {
                                name_for_sort: name_str.clone(),
                                display_name: quote_if_needed(&name_str),
                                perms: if flags.l { String::from("-?????????") } else { String::new() },
                                links: if flags.l { String::from("?") } else { String::new() },
                                user: if flags.l { String::from("?") } else { String::new() },
                                group: if flags.l { String::from("?") } else { String::new() },
                                size: if flags.l { String::from("?") } else { String::new() },
                                date: if flags.l { String::from("?") } else { String::new() },
                                sym_suffix: String::new(),
                            });
                        }
                    }
                }
            }
            sort_entries(&mut file_entries);
            print_entries(&file_entries, flags, Some(total_blocks));
        }
    }
}

fn build_file_entry(full_path: &Path, name_str: String, metadata: &Metadata, flags: &LsFlags) -> (FileEntry, u64) {
    let mut display_name = quote_if_needed(&name_str);
    let mut perms = String::new();
    let mut links = String::new();
    let mut user = String::new();
    let mut group = String::new();
    let mut size = String::new();
    let mut date = String::new();
    let mut sym_suffix = String::new();
    let mut blocks = 0;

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
        perms = format_permissions(metadata.permissions().mode(), full_path);
        links = get_links_count(metadata);
        let (u, g) = get_user_and_group(metadata);
        user = u;
        group = g;
        size = format_size(metadata);
        date = format_file_date(metadata.modified().unwrap_or(SystemTime::now()));
        
        if metadata.file_type().is_symlink() {
            if let Some(target) = get_symlink_target(full_path) {
                let mut target_display = quote_if_needed(&target);
                
                if flags.f {
                    if let Ok(target_meta) = fs::metadata(full_path) {
                        let t_type = target_meta.file_type();
                        if target_meta.is_dir() {
                            target_display.push('/');
                        } else if t_type.is_fifo() {
                            target_display.push('|');
                        } else if t_type.is_socket() {
                            target_display.push('=');
                        } else if target_meta.permissions().mode() & 0o111 != 0 {
                            target_display.push('*');
                        }
                    }
                }
                sym_suffix = format!(" -> {}", target_display);
            }
        }
        
        blocks = get_blocks(metadata);
    }

    (
        FileEntry { name_for_sort: name_str, display_name, perms, links, user, group, size, date, sym_suffix },
        blocks
    )
}

fn sort_entries(entries: &mut Vec<FileEntry>) {
    entries.sort_by(|a, b| compare_names(&a.name_for_sort, &b.name_for_sort)); 
}

fn print_entries(entries: &[FileEntry], flags: &LsFlags, total_blocks: Option<u64>) {
    if flags.l {
        if let Some(total) = total_blocks {
                println!("total {}", total);
        }

        let mut max_links = 0; let mut max_user = 0; let mut max_group = 0; let mut max_size = 0;
        for entry in entries {
            if entry.links.len() > max_links { max_links = entry.links.len(); }
            if entry.user.len() > max_user { max_user = entry.user.len(); }
            if entry.group.len() > max_group { max_group = entry.group.len(); }
            if entry.size.len() > max_size { max_size = entry.size.len(); }
        }
        for entry in entries {
            println!("{} {:>w_links$} {:<w_user$} {:<w_group$} {:>w_size$} {} {}{}",
                entry.perms, entry.links, entry.user, entry.group, entry.size, entry.date, entry.display_name, entry.sym_suffix,
                w_links = max_links, w_user = max_user, w_group = max_group, w_size = max_size
            );
        }
    } else {
        let mut max_name_len = 0;
        for entry in entries {
            if entry.display_name.len() > max_name_len { max_name_len = entry.display_name.len(); }
        }
        let term_width = 80; let col_width = max_name_len + 2; 
        let cols = if term_width / col_width > 0 { term_width / col_width } else { 1 };
        for (index, entry) in entries.iter().enumerate() {
            print!("{:<width$}", entry.display_name, width = col_width);
            if (index + 1) % cols == 0 { println!(); }
        }
        if entries.len() % cols != 0 { println!(); }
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

    let has_acl = xattr::list(file_path)
        .map(|iter| {
            iter.into_iter().any(|name| {
                name == std::ffi::OsStr::new("system.posix_acl_access") ||
                name == std::ffi::OsStr::new("system.posix_acl_default")
            })
        })
        .unwrap_or(false);

    if has_acl {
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
    let timestamp = Timestamp::try_from(modified_time).unwrap_or_else(|_| Timestamp::now());
    let local_datetime = timestamp.to_zoned(TimeZone::system());
    let six_months_duration = Duration::from_secs(180 * 24 * 60 * 60);
    let is_older_than_six_months_or_future =
        match current_time.duration_since(modified_time) {
            Ok(elapsed_duration) => elapsed_duration > six_months_duration,
            Err(_) => true,
        };
    if is_older_than_six_months_or_future {
        local_datetime.strftime("%b %e  %Y").to_string()
    } else {
        local_datetime.strftime("%b %e %H:%M").to_string()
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

pub fn quote_if_needed(name: &str) -> String {
    let special_chars = [' ', '!', '"', '#', '$', '&', '\'', '(', ')', '*', ';', '<', '>', '?', '[', '\\', ']', '^', '`', '{', '|', '}', '~'];
    
    let needs_quotes = name.chars().any(|c| special_chars.contains(&c) || c.is_control());
    
    if !needs_quotes && !name.is_empty() {
        return name.to_string();
    }
    
    let mut result = String::new();
    let mut in_quotes = false;
    
    for c in name.chars() {
        if c == '\n' || c == '\t' || c == '\r' || c.is_control() {
            if in_quotes {
                result.push('\'');
                in_quotes = false;
            }
            match c {
                '\n' => result.push_str("$'\\n'"),
                '\t' => result.push_str("$'\\t'"),
                '\r' => result.push_str("$'\\r'"),
                _ => result.push_str(&format!("$'\\x{:02x}'", c as u8)),
            }
        } else if c == '\'' {
            if in_quotes {
                result.push('\'');
                in_quotes = false;
            }
            result.push_str("\\'");
        } else {
            if !in_quotes {
                result.push('\'');
                in_quotes = true;
            }
            result.push(c);
        }
    }
    
    if in_quotes {
        result.push('\'');
    }
    
    if result.is_empty() {
        return "''".to_string();
    }
    
    result
}

fn compare_names(a: &str, b: &str) -> std::cmp::Ordering {
    let rank = |s: &str| {
        if s == "." { 0 }
        else if s == ".." { 1 }
        else { 2 }
    };

    let rank_a = rank(a);
    let rank_b = rank(b);

    if rank_a != rank_b {
        return rank_a.cmp(&rank_b);
    }

    let clean_key = |s: &str| -> String {
        s.chars()
            .filter(|c| c.is_alphanumeric())
            .collect::<String>()
            .to_lowercase()
    };

    let key_a = clean_key(a);
    let key_b = clean_key(b);

    let compare = key_a.cmp(&key_b);
    
    if compare == std::cmp::Ordering::Equal {
        b.cmp(a)
    } else {
        compare
    }
}