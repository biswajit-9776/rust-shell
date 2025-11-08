use shelllib::*;
#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    // TODO: Uncomment the code below to pass the first stage
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let mut buf = String::new();
        match io::stdin().read_line(&mut buf) {
            Ok(_) => {
                match parse_command(&buf) {
                    Ok(command) => {exceute_command(command)},
                    Err(s) => println!("{}", s),
                }
            }
            Err(err) => {
                println!("{}", err)
            }
        }
    }
}
