#[allow(unused_imports)]
use std::io::{self, Write};
use std::{process};

fn main() {
    // TODO: Uncomment the code below to pass the first stage
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let mut command = String::new();
        match io::stdin().read_line(&mut command) {
            Ok(_) => {
                if command.as_str().trim() == "exit 0" {
                    process::exit(0);
                }
                println!("{}: command not found", command.trim())
            },
            Err(err) => {
                println!("{}", err)
            }
        }
    }
}
