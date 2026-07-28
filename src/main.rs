mod ui;
mod parser;
use std::io;
use crate::ui::{print_welcome, display};
use crate::parser::{parse_input};

fn main() {
    print_welcome();
    loop {
        display();
        let mut input = String::new();
        io::stdin().read_line(&mut input)
        .expect("Failed to read line");
        parse_input(&mut input)
    }
}
