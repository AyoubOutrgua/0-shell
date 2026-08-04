use crate::types::{ShellState};
use std::io::{self, Write};

const BANNER: &str = "
    ██████╗        ███████╗██╗  ██╗███████╗██╗     ██╗     
    ██╔═████╗      ██╔════╝██║  ██║██╔════╝██║     ██║     
    ██║██╔██║█████╗███████╗███████║█████╗  ██║     ██║     
    ████╔╝██║╚════╝╚════██║██╔══██║██╔══╝  ██║     ██║     
    ╚██████╔╝      ███████║██║  ██║███████╗███████╗███████╗
     ╚═════╝       ╚══════╝╚═╝  ╚═╝╚══════╝╚══════╝╚══════╝
";

const GREEN: &str = "\x1b[32m";
const RESET: &str = "\x1b[0m";

pub fn print_welcome() {
    println!("{GREEN}{}{RESET}", BANNER);
}

pub fn display(shell_state: &ShellState) {
    print!("{GREEN}{}$ {RESET}", shell_state.current_path);
    io::stdout().flush().unwrap();
}