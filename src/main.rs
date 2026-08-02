mod ui;
mod parser;
mod types;
mod commands;

use std::io;
use std::io::Write;
use crate::ui::{print_welcome, display};
use crate::parser::{parse_input};
use crate::types::ParseState;

fn main() {
    print_welcome();
    'main_loop: loop {
        display();
        let mut input = String::new();
        let mut n = io::stdin().read_line(&mut input)
        .expect("Failed to read line");
        if n == 0 {
            break;
        }
        let mut parse_state: ParseState = parse_input(&mut input);
        while parse_state == ParseState::IncomplateQuotes || parse_state == ParseState::IncomplateLineContinuation {
            print!("> ");
            io::stdout().flush().unwrap();
            if parse_state == ParseState::IncomplateLineContinuation {
                input = input.trim_end_matches('\n').to_string();
                input = input.trim_end_matches('\\').to_string();
            }
            n = io::stdin().read_line(&mut input)
            .expect("Failed to read line");
            if n == 0 {
                break 'main_loop;
            }
            parse_state = parse_input(&mut input);
        }
    }
}
