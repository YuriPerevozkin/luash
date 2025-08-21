use mlua::prelude::*;
use std::io::{self, BufRead, Write};
use std::env;

fn main() {
    let lua = Lua::new();
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    loop {
        let current_dir = match env::current_dir() {
            Ok(path) => path,
            Err(e) => panic!("What happend? {}", e),
        };

        print!("\r[{}]> ", current_dir.display());
        stdout.flush().unwrap();

        let mut code = String::new();

        stdin.read_line(&mut code).expect("Failed to read line");

        if code.ends_with("\t\n") {
            code.clear();

            while !code.ends_with("\t\n") {
                print!("\r| ");
                stdout.flush().unwrap();
                let input = stdin.lock().lines().next().unwrap().unwrap();
                code += &format!("{}\n", input);
            }
        }

        lua.load(code).exec().unwrap();
    }
}
