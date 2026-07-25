mod ui;
use std::io;
use crate::ui::{print_welcome, display};

fn main() {
    print_welcome();
    loop {
        display();
        let mut input = String::new();
        io::stdin().read_line(&mut input)
        .expect("Failed to read line");
    }
}
