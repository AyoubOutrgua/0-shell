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
    println!("{}", BANNER);
}

pub fn display() {
    if let Ok(path) = env::current_dir() {
        let path_string = path.display().to_string();
        print!("{}$ ",path_string);
    }else {
        print!("$ ");
    }
    io::stdout().flush().unwrap();
}