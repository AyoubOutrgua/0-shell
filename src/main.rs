mod ui;
mod parser;
mod types;
mod commands;
mod input;
mod helpers;

use std::io;
use std::io::Write;
use crate::ui::{print_welcome, display};
use crate::parser::{parse_input};
use crate::types::ParseState;
use crate::input::read_input;
use crate::types::{ReadResult};

fn main() {
    print_welcome();
    'main_loop: loop {
        display();


        let mut input = match read_input() {
            ReadResult::Input(input) => input,
            ReadResult::CtrlD => break,
            ReadResult::CtrlC => continue,
        };

        let mut parse_state: ParseState = parse_input(&mut input);
        
        while parse_state == ParseState::IncomplateQuotes
                || parse_state == ParseState::IncomplateLineContinuation {
            print!("> ");
            io::stdout().flush().unwrap();

            let extra = match read_input() {
                ReadResult::Input(input) => input,
                ReadResult::CtrlD => break 'main_loop,
                ReadResult::CtrlC => continue 'main_loop,
            };

            if parse_state == ParseState::IncomplateQuotes {
                input.push('\n');
            }

            input.push_str(&extra);

            parse_state = parse_input(&mut input);
        }
    }
}
