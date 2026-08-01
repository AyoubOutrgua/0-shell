pub mod types;    
pub mod commands; 
mod ui;

use std::io;
// use crate::ui::{print_welcome, display};
use crate::types::LsFlags;
use crate::commands::ls;

fn main() {
    // print_welcome();

    println!("==========================================");
    println!("🧪 TESTING AREA - UNIX CLONE BEHAVIOR");
    println!("==========================================");
    
    // 1. Test Multiple Paths & Sorting (Like: ls -a src .)
    // Expected: It should sort the folders ('.' comes before 'src'), 
    // print them horizontally, and include hidden files.
    let test_1 = LsFlags { 
        l: false, 
        a: true, 
        f: false, 
        path: vec![String::from("src/commands"), String::from(".")] 
    };
    println!("--- Test 1: ls -a src . ---");
    ls::execute(&test_1);

    // 2. Test Errors First + Formatting (Like: ls -F . src fake_dir)
    // Expected: The error for 'fake_dir' MUST print at the very top, 
    // then it should print '.' and 'src' horizontally with '/' appended to folders.
    let test_2 = LsFlags { 
        l: false, 
        a: true, 
        f: true, 
        path: vec![String::from("."), String::from("src"), String::from("fake_dir")] 
    };
    println!("\n\n--- Test 2: ls -F . src fake_dir ---");
    ls::execute(&test_2);

    // 3. Test Max Combo (Like: ls -Fa src)
    // Expected: Show hidden files + format indicators, sorted ASCII style.
    let test_3 = LsFlags { 
        l: false, 
        a: true, 
        f: true, 
        path: vec![String::from("src")] 
    };
    println!("\n\n--- Test 3: ls -Fa src ---");
    ls::execute(&test_3);

    println!("\n==========================================");

    /* loop {
        display();
        let mut input = String::new();
        io::stdin().read_line(&mut input)
        .expect("Failed to read line");
    }
    */
}