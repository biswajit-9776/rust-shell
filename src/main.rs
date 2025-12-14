use rustyline::{CompletionType, Editor, config::Configurer, history::DefaultHistory};
use shelllib::*;
use std::{env::var, fs::File};
use std::io::Read;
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
    r1.set_completion_type(CompletionType::List);
    r1.set_auto_add_history(true);
    let mut history = History::new();
    let histfile = std::env::var("HISTFILE");
    match histfile {
        Ok(s) => {
            match File::open(s) {
                Ok(mut file) => {
                    let mut buffer = vec![];
                    file.read_to_end(&mut buffer)
                        .expect("Cannot read from input file");
                    let s = String::from_utf8(buffer).unwrap();
                    let items: Vec<&str> = s.split('\n').collect();
                    for &item in &items {
                        if !item.is_empty() {
                            history.commands.push(item.to_string());
                        }
                    }
                },
                Err(err) => {

                }
            }
            
        },
        Err(err) => {

        }
    }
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
