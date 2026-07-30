use crate::types::LsFlags;
use std::fs;

pub fn execute(flags: &LsFlags) {
    let target_path = if flags.path.is_empty(){
        "."
    }else {
        flags.path[0].as_str()
    };

    // println!("Target path is: {}", target_path);
    match fs::read_dir(target_path) {
        Ok(entries) => {
            for entry in entries {
                if let Ok(file) = entry {
                    let file_name = file.file_name();
                    let name_str = file_name.to_string_lossy();
                    // println!("{}",name_str)
                    if !name_str.starts_with('.') || flags.a {
                        println!("{}", name_str);
                    }
                }
            }
        }
        Err(e) => {
            eprintln!("ls: cannot access '{}': {}", target_path, e);
        }
    }
}