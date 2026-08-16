use crate::types::{MvArgs};
use std::path::Path;
use crate::helpers::{format_error};

pub fn execute_mv(mv: MvArgs) {
    let destination = mv.destination;
    let source = mv.sources;

    let destination_path = Path::new(&destination);

    if destination_path.exists() {
        if destination_path.is_file() {
            move_to_file(source, destination_path)
        } else if destination_path.is_dir() {
            for item in source {
                let source_path = Path::new(&item);
                if let Some(name) = source_path.file_name() {
                    let new_path = destination_path.join(name);
                    rename(&item, &new_path);
                } else {
                    eprintln!("mv: invalid source '{}'", item);
                }
            }
        } else {
            eprintln!("unsupported destination");
        }
    } else {
        move_to_file(source, destination_path)
    }
}

fn rename(source: &str, destination: &Path) {
    let src = std::fs::canonicalize(source);
    let dst = std::fs::canonicalize(destination);

    if let (Ok(src), Ok(dst)) = (src, dst) {
        if src == dst {
            eprintln!("mv: '{}' and '{}' are the same", source, destination.display());
            return;
        }
    }

    match std::fs::rename(source, destination) {
        Ok(_) => (),
        Err(err) => eprintln!("mv: '{}' {}", destination.display(), format_error(&err)),
    }
}

fn move_to_file(source: Vec<String>, destination: &Path) {
    if source.len() == 1 {
        if let Some(source_file) = source.first() {
            rename(source_file, destination);
        }
    } else if !destination.is_dir() {
        eprintln!("mv: destination '{}' is not a directory", destination.display());
    } else {
        eprintln!("mv: too many arguments");
    }
}