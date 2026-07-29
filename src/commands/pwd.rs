use std::env;
pub fn execute_pwd() {
    if let Ok(path) = env::current_dir() {
        let path_string = path.display().to_string();
        println!("{}",path_string);
    }
}