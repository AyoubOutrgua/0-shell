use std::env;
use std::io::{self, Write};

const BANNER: &str = "
    ██████╗        ███████╗██╗  ██╗███████╗██╗     ██╗     
    ██╔═████╗      ██╔════╝██║  ██║██╔════╝██║     ██║     
    ██║██╔██║█████╗███████╗███████║█████╗  ██║     ██║     
    ████╔╝██║╚════╝╚════██║██╔══██║██╔══╝  ██║     ██║     
    ╚██████╔╝      ███████║██║  ██║███████╗███████╗███████╗
     ╚═════╝       ╚══════╝╚═╝  ╚═╝╚══════╝╚══════╝╚══════╝
";

pub fn print_welcome() {
    println!("\x1b[32m{}\x1b[0m", BANNER);
}

pub fn display() {
    if let Ok(path) = env::current_dir() {
        let path_string = path.display().to_string();
        print!("\x1b[32m{}$\x1b[0m ",path_string);
    }else {
        print!("\x1b[32m$\x1b[0m ");
    }
    io::stdout().flush().unwrap();
}