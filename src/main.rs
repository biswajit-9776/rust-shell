use rustyline::{history::DefaultHistory, Editor};
use shelllib::*;
#[allow(unused_imports)]
use std::io::{self, Write};

mod autocompletion;
mod history;
use autocompletion::ShellCompleter;
use history::History;
fn main() {
    let mut r1 = Editor::<ShellCompleter, DefaultHistory>::new().unwrap();
    let completer = ShellCompleter::new();

    r1.set_helper(Some(completer));
    let mut history = History::new();
    loop {
        let line = r1.readline("$ ");
        match line {
            Ok(buf) => match parse_command(&buf) {
                Ok(command) => {
                    history.commands.push(buf.clone());
                    if buf.trim().starts_with("history") {
                        history.history(&buf);
                    } else {
                        exceute_command(command);
                    }
                }
                Err(s) => println!("{}", s),
            },
            Err(err) => {
                println!("{}", err)
            }
        }
    }
}
