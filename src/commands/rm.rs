use crate::types::{RmFlag};

pub fn execute_rm(rm: RmFlag) {
    if rm.r {
        for path in rm.path {
            match std::fs::metadata(&path) {
                Ok(metadata) => {
                    if metadata.is_file() {
                        remove_file(path);
                    } else if metadata.is_dir() {
                        match std::fs::remove_dir_all(&path) {
                            Ok(_) => (),
                            Err(err) => println!("rm: '{}' {}", path, err.to_string()),
                        }
                    }
                },
                Err(err) => println!("rm: '{}': {}", path, err.to_string()),
            }
        }
    } else {
        for file in rm.path {
            remove_file(file);
        }
    }
}

fn remove_file(file: String) {
    match std::fs::remove_file(&file) {
        Ok(_) => (),
        Err(err) => println!("rm: '{}' {}", file, err.to_string()),
    }
}