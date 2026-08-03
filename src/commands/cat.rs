// use std::io;
use crate::input::read_input;
use crate::types::{ReadResult};
use crate::helpers::{format_error};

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
            match std::fs::read_to_string(&token) {
                Ok(content) => print!("{}", content),
                Err(err) => println!("cat: '{}' {}",token, format_error(&err)),
            }
        }
    }
}