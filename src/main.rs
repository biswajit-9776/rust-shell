use rustyline::{config::Configurer, history::DefaultHistory, CompletionType, Editor};
use shelllib::*;
use std::fs::File;
#[allow(unused_imports)]
use std::io::{self, Write};
use std::{fs::OpenOptions, io::Read};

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
        Ok(ref s) => match File::open(s) {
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
            }
            Err(err) => {
                eprintln!("{}", err);
            }
        },
        Err(_) => {}
    }
    loop {
        let line = r1.readline("$ ");
        match line {
            Ok(buf) => match parse_command(&buf) {
                Ok(command) => {
                    history.commands.push(buf.clone());
                    if buf.trim().starts_with("history") {
                        history.history(&buf);
                    } else if buf.trim() == "exit" {
                        match histfile {
                            Ok(ref s) => {
                                match OpenOptions::new()
                                    .read(true)
                                    .append(true)
                                    .write(true)
                                    .create(true)
                                    .open(s)
                                {
                                    Ok(mut file) => {
                                        let mut buffer = vec![];
                                        file.read_to_end(&mut buffer)
                                            .expect("Cannot read from input file");
                                        let s = String::from_utf8(buffer).unwrap();
                                        let items: Vec<&str> = s.split("\n").collect();
                                        let mut contents = vec![];
                                        for (i, item) in history.commands.iter().enumerate() {
                                            if i >= items.len() - 1 {
                                                contents.push(item.clone());
                                            }
                                        }
                                        file.write_all(contents.join("\n").as_bytes()).unwrap();
                                        file.write_all("\n".as_bytes()).unwrap();
                                    }
                                    Err(err) => {
                                        eprintln!("{}", err);
                                    }
                                }
                            }
                            Err(_) => {}
                        }
                        exceute_command(command);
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
