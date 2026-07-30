pub fn execute_echo(tokens: Vec<String>) {
    for (i, token) in tokens.iter().enumerate() {
        print!("{}", token);
        if i < tokens.len() - 1 {
            print!(" ");
        }
    }
    println!();
}