use crate::types::{CpArgs};
use std::path::Path;

pub fn execute_cp(cp: CpArgs) {
    let destination = cp.destination;
    let source = cp.sources;

    let destination_path = Path::new(&destination);

    if destination_path.exists() {
        if destination_path.is_file() {
            copy_to_file(source, destination_path)
        } else {

        }
    } else {
        copy_to_file(source, destination_path)
    }
}

fn copy(source: &str, destination: &Path) {
    match std::fs::copy(source, destination) {
        Ok(_) => (),
        Err(err) => println!("cp: {}", err),
    }
}

fn copy_to_file(source: Vec<String>, destination: &Path) {
    if source.len() == 1 {
        if let Some(source_file) = source.first() {
            copy(source_file, destination);
        }
    } else {
        println!("cp: too many arguments");
    }
}