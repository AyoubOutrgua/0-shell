pub fn execute_cd(tokens: Vec<String>) {
    if tokens.is_empty() {
        match std::env::var("HOME") {
            Ok(home) => execute(&home),
            Err(err) => println!("cd: {}",err.to_string()),
        }
        return;
    }
    if let Some(path) = tokens.first() {
        execute(path);
    }
}

fn execute(path: &str) {
    match std::env::set_current_dir(path) {
        Ok(_) => (),
        Err(err) => println!("cd: '{}' {}", path, err.to_string()),
    }
}