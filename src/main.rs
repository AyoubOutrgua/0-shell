mod ui;
mod parser;
mod types;
mod commands;
mod input;
mod helpers;

use std::io::{self, Write};
use crate::ui::{print_welcome, display};
use crate::parser::{handle_input};
use crate::types::{ParseState, ReadResult, ShellState};
use crate::input::{read_input};

fn main() {
    let x = print_welcome();
    println!("x => {:?}", x);
    let mut shell_state = ShellState::new();
    
    'main_loop: loop {
        display(&shell_state);

        let mut input = match read_input() {
            ReadResult::Input(input) => input,
            ReadResult::CtrlD => {
                println!();
                println!("exit");
                break
            },
            ReadResult::CtrlC => continue,
        };

        let mut parse_state: ParseState = handle_input(&mut input, &mut shell_state);
        
        while parse_state == ParseState::IncomplateQuotes
                || parse_state == ParseState::IncomplateLineContinuation {
            print!("> ");
            if let Err(err) = io::stdout().flush() {
                eprintln!("Error writing to stdout: {}", err);
            }

            let extra = match read_input() {
                ReadResult::Input(input) => input,
                ReadResult::CtrlD => {
                    println!();
                    println!("exit");
                    break 'main_loop;
                },
                ReadResult::CtrlC => continue 'main_loop,
            };

            if parse_state == ParseState::IncomplateLineContinuation {
                input.pop();
            }

            if parse_state == ParseState::IncomplateQuotes {
                input.push('\n');
            }

            input.push_str(&extra);

            parse_state = handle_input(&mut input, &mut shell_state);
        }
    }
}