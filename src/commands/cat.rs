// use std::io;
use crate::input::read_input;
use crate::types::{ReadResult};
use crate::helpers::{format_error};
// use crate::helpers::{format_error};
use crate::io;
use std::fs::File;
use std::path::Path;

pub fn execute_cat(tokens: Vec<String>) {
    if tokens.is_empty() {
        loop {
            match read_input() {
                ReadResult::Input(input) => {
                    println!("{}", input);
                },
                ReadResult::CtrlD => {
                    println!();
                    break
                },
                ReadResult::CtrlC => return,
            };
        }
    } else {
        for token in tokens {
            let source_path = Path::new(&token);
            let file_open = File::open(source_path);
            match file_open {
                Ok(mut f) => {
                    match io::copy(&mut f, &mut io::stdout()) {
                        Ok(_) => (),
                        Err(err) => eprintln!("cat: '{}' {}", &token, format_error(&err)),
                    }
                }
                Err(err) => eprintln!("cat: '{}' {}", &token, format_error(&err)),
            }
        }
    }
}