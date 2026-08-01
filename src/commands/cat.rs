use std::io;

pub fn execute_cat(tokens: Vec<String>) {
    if tokens.is_empty() {
        let mut line = String::new();
        loop {
            let n = io::stdin().read_line(&mut line)
            .expect("Failed to read line");

            if n == 0 {
                break;
            }
            print!("{}", line);
            line.clear();

        }
    } else {
        for token in tokens {
            match std::fs::read_to_string(&token) {
                Ok(content) => print!("{}", content),
                Err(err) => println!("cat: '{}' {}",token, err),
            }
        }
    }
}