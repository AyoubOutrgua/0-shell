pub mod types;    // Bach t9dr t-khdem b LsFlags
pub mod commands; // Bach t9dr t-3iyet l ls::execute
mod ui;

use std::io;
use crate::ui::{print_welcome, display};
use crate::types::LsFlags;
use crate::commands::ls;

fn main() {
    print_welcome();

    // ==========================================
    // L-BLASSA DYAL TEST (Mocking)
    // ==========================================
    let test_flags_empty = LsFlags {
        l: false,
        a: true,
        f: false,
        path: vec![], 
    };
    println!("--- Testing: ls ---");
    ls::execute(&test_flags_empty);

    let test_flags_with_path = LsFlags {
        l: false,
        a: false,
        f: false,
        path: vec![String::from("src")], 
    };
    println!("\n--- Testing: ls src ---");
    ls::execute(&test_flags_with_path);
    // ==========================================

    /* Commentina had l-loop bach ma-t-blokinach f t-test.
       Mnin ysali sa7bek l-parser, ghadi n-ms7ou t-test l-fo9ani 
       w n-rdou had l-loop tkhdem.
    
    loop {
        display();
        let mut input = String::new();
        io::stdin().read_line(&mut input)
        .expect("Failed to read line");
    }
    */
}