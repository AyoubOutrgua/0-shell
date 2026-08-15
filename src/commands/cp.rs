use crate::types::{CpArgs};
use std::path::Path;
use crate::helpers::{format_error};

pub fn execute_cp(cp: CpArgs) {
    let destination = cp.destination;
    let source = cp.sources;

    let destination_path = Path::new(&destination);

    if destination_path.exists() {
        if destination_path.is_file() {
            copy_to_file(source, destination_path)
        } else if destination_path.is_dir() {
            for item in source {
                let source_path = Path::new(&item);
                if let Some(name) = source_path.file_name() {
                    let new_path = destination_path.join(name);
                    copy(&item, &new_path);
                } else {
                    eprintln!("cp: invalid source '{}'", item);
                }
            }
        } else {
            eprintln!("unsupported destination");
        }
    } else {
        copy_to_file(source, destination_path)
    }
}

fn copy(source: &str, destination: &Path) {
    let src = std::fs::canonicalize(source);
    let dst = std::fs::canonicalize(destination);

    if let (Ok(src), Ok(dst)) = (src, dst) {
        if src == dst {
            eprintln!("cp: '{}' and '{}' are the same", source, destination.display());
            return;
        }
    }

    match std::fs::copy(source, destination) {
        Ok(_) => (),
        Err(err) => eprintln!("cp: '{}' {}", destination.display(), format_error(&err)),
    }
}

fn copy_to_file(source: Vec<String>, destination: &Path) {
    if source.len() == 1 {
        if let Some(source_file) = source.first() {
            copy(source_file, destination);
        }
    } else if !destination.is_dir() {
        eprintln!("cp: destination '{}' is not a directory", destination.display());
    } else {
        eprintln!("cp: too many arguments");
    }
}