use crate::types::{RmFlag};
use crate::helpers::{format_error};
use std::path::{Component, Path};

pub fn execute_rm(rm: RmFlag) {
    'paths: for path in rm.path {
        if rm.r {
            match std::fs::metadata(&path) {
                Ok(metadata) => {
                    if metadata.is_file() {
                        remove_file(path);
                    } else if metadata.is_dir() {

                        match Path::new(&path).components().last() {
                            Some(Component::CurDir | Component::ParentDir) => {
                                println!(
                                    "rm: refusing to remove '.' or '..' directory: skipping '{}'",
                                    path
                                );
                                continue 'paths;
                            }
                            Some(Component::RootDir) => {
                                println!(
                                    "rm: refusing to remove '/' directory: skipping '{}'",
                                    path
                                );
                                continue 'paths;
                            }
                            _ => {}
                        }

                        match std::fs::remove_dir_all(&path) {
                            Ok(_) => (),
                            Err(err) => println!("rm: '{}' {}", path, format_error(&err)),
                        }
                    }
                },
                Err(err) => println!("rm: '{}': {}", path, format_error(&err)),
            }

        } else {
            remove_file(path);
        }
    }
}

fn remove_file(path: String) {
    match std::fs::remove_file(&path) {
        Ok(_) => (),
        Err(err) => println!("rm: '{}' {}", path, format_error(&err)),
    }
}