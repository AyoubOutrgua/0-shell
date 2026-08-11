use crossterm::terminal::{enable_raw_mode, disable_raw_mode};
use crossterm::event::{read, Event, KeyCode, KeyModifiers};
use std::io::{self, Write};
use crate::types::{ReadResult};


pub fn read_input() -> ReadResult {
    let mut input_buffer = String::new();

    if enable_raw_mode().is_err() {
        eprintln!("Error: change teminale mode!");
        return ReadResult::CtrlD;
    }

    loop {
        let event = match read() {
            Ok(event) => event,
            Err(err) => {
                eprintln!("read error: {}", err);
                let _ = disable_raw_mode();
                return ReadResult::CtrlD;
            },
        };

        if let Event::Key(key_event) = event {
            match key_event.code {
                KeyCode::Char(c) => {
                    if key_event.modifiers == KeyModifiers::CONTROL && c == 'd' {
                        let _ = disable_raw_mode();
                        return ReadResult::CtrlD;
                    }
                    if key_event.modifiers == KeyModifiers::CONTROL && c == 'c' {
                        input_buffer.clear();

                        print!("\r\n");
                        if let Err(err) =  io::stdout().flush() {
                            eprintln!("Error writing to stdout: {}", err);
                        }

                        let _ = disable_raw_mode();
                        return ReadResult::CtrlC;
                    }

                    print!("{}", c);
                    if let Err(err) = io::stdout().flush() {
                        eprintln!("Error writing to stdout: {}", err);
                    }
                    
                    input_buffer.push(c);
                },
                KeyCode::Enter => {
                    print!("\r\n");
                    if let Err(err) =  io::stdout().flush() {
                        eprintln!("Error writing to stdout: {}", err);
                    }

                    let _ = disable_raw_mode();
                    return ReadResult::Input(input_buffer);
                },
                _ => {}
            }
        }
    }
}