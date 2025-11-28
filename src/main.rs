use rustyline::{Editor, history::DefaultHistory};
use shelllib::*;
#[allow(unused_imports)]
use std::io::{self, Write};

mod autocompletion;
use crate::autocompletion::ShellCompleter;
fn main() {
    let mut r1 = Editor::<ShellCompleter, DefaultHistory>::new().unwrap();
    let completer = ShellCompleter::new();

    r1.set_helper(Some(completer));
    loop {
        let line = r1.readline("$ ");
        match line {
            Ok(buf) => match parse_command(&buf) {
                Ok(command) => exceute_command(command),
                Err(s) => println!("{}", s),
            },
            Err(err) => {
                println!("{}", err)
            }
        }
    }
}
