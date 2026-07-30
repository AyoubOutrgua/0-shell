pub mod types;    
pub mod commands; 
mod ui;

use std::io;
use crate::ui::{print_welcome, display};
use crate::types::LsFlags;
use crate::commands::ls;

fn main() {
    print_welcome();

    // ==========================================
    // L-BLASSA DYAL TEST (Mocking) - SCENARIOS
    // ==========================================
    
    // 1. ls 3adiya f l-dossier l-7ali (No flags)
    // Khassha t-byin l-fichiers l-3adiyin bla slash f l-kher w bla l-mkhabyin
    let test_1 = LsFlags { l: false, a: false, f: false, path: vec![] };
    println!("--- Test 1: ls ---");
    ls::execute(&test_1);

    // 2. ls -a (Show hidden)
    // Khassha t-zid t-byin .git w .gitignore
    let test_2 = LsFlags { l: false, a: true, f: false, path: vec![] };
    println!("\n--- Test 2: ls -a ---");
    ls::execute(&test_2);

    // 3. ls -F (Classify)
    // Khassha t-zid '/' f l-kher dyal src, target... w ma-t-byinch l-mkhabyin
    let test_3 = LsFlags { l: false, a: false, f: true, path: vec![] };
    println!("\n--- Test 3: ls -F ---");
    ls::execute(&test_3);

    // 4. ls -a -F (Combination: Hidden + Classify)
    // Khassha t-byin kolchi, w zid .git khassha t-ban haka: .git/ 
    let test_4 = LsFlags { l: false, a: true, f: true, path: vec![] };
    println!("\n--- Test 4: ls -a -F ---");
    ls::execute(&test_4);

    // 5. ls src (Path specifique)
    // Khassha t-dkhl l src w t-byin main.rs, ui, types.rs bla slash
    let test_5 = LsFlags { l: false, a: false, f: false, path: vec![String::from("src")] };
    println!("\n--- Test 5: ls src ---");
    ls::execute(&test_5);

    // 6. ls -F src (Path specifique + Classify)
    // Khassha t-byin dakchi li wst src, w t-zid '/' l dossiers b7al commands/ w ui/
    let test_6 = LsFlags { l: false, a: false, f: true, path: vec![String::from("src")] };
    println!("\n--- Test 6: ls -F src ---");
    ls::execute(&test_6);
    // ==========================================

    /* loop {
        display();
        let mut input = String::new();
        io::stdin().read_line(&mut input)
        .expect("Failed to read line");
    }
    */
}