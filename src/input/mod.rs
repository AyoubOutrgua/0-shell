use crossterm::terminal::{enable_raw_mode, disable_raw_mode};
use crossterm::event::{read, Event, KeyCode, KeyModifiers};
use std::io::{self, Write};
use crate::types::{ReadResult};


pub fn read_input() -> ReadResult {
    let mut input_buffer = String::new();

    enable_raw_mode().unwrap();

    loop {
        if let Event::Key(key_event) = read().unwrap() {
            match key_event.code {
                KeyCode::Char(c) => {
                    if key_event.modifiers == KeyModifiers::CONTROL && c == 'd' {
                        disable_raw_mode().unwrap();
                        return ReadResult::CtrlD;
                    }
                    if key_event.modifiers == KeyModifiers::CONTROL && c == 'c' {
                        input_buffer.clear();

                        print!("\r\n");
                        io::stdout().flush().unwrap();

                        disable_raw_mode().unwrap();
                        return ReadResult::CtrlC;
                    }

                    print!("{}", c);
                    io::stdout().flush().unwrap();
                    
                    input_buffer.push(c);
                },
                KeyCode::Enter => {
                    print!("\r\n");
                    io::stdout().flush().unwrap();

                    disable_raw_mode().unwrap();
                    return ReadResult::Input(input_buffer);
                },
                KeyCode::Backspace => {
                    if !input_buffer.is_empty() {
                        input_buffer.pop();

                        print!("\x08 \x08");
                        io::stdout().flush().unwrap();
                    }
                }
                _ => {}
            }
        }
    }
}