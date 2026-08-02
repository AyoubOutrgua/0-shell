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
const GREEN: &str = "\x1b[32m";
const RESET: &str = "\x1b[0m";

pub fn print_welcome() {
    println!("{GREEN}{}{RESET}", BANNER);
}

pub fn display() {
    if let Ok(path) = env::current_dir() {
        let path_string = path.display().to_string();
        print!("{GREEN}{}$ {RESET}",path_string);
    }else {
        print!("{GREEN}$ {RESET}");
    }
    io::stdout().flush().unwrap();
}