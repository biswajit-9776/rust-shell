use std::io::Write;
use std::{
    fs::{self, OpenOptions},
    io::Read,
};

use shelllib::parse_input;

pub struct History {
    pub commands: Vec<String>,
}

impl History {
    pub fn append_to_file(&mut self, input: Vec<String>, index: usize) {
        let file_name = if index >= input.len() {
            eprintln!("No file name provided to append to history");
            return;
        } else {
            &input[index]
        };
        match OpenOptions::new()
            .write(true)
            .append(true)
            .create(true)
            .open(file_name)
        {
            Ok(mut file) => {
                let mut contents = self.commands.join("\n");
                contents.push('\n');
                file.write_all(contents.as_bytes()).unwrap();
            },
            Err(err) => {
                println!("{}", err);
            }
        }
    }
    pub fn append_from_file(&mut self, input: Vec<String>, index: usize) {
        let file = if index >= input.len() {
            eprintln!("No file name provided to append to history");
            return;
        } else {
            &input[index]
        };
        match fs::OpenOptions::new().read(true).open(file) {
            Ok(mut file) => {
                let mut buffer = vec![];
                file.read_to_end(&mut buffer)
                    .expect("Cannot read from input file");
                let s = String::from_utf8(buffer).unwrap();
                let items: Vec<&str> = s.split('\n').collect();
                for &item in &items {
                    if !item.is_empty() {
                        self.commands.push(item.to_string());
                    }
                }
            }
            Err(err) => {
                println!("{}", err);
            }
        }
    }
    pub fn new() -> Self {
        History { commands: vec![] }
    }
    pub fn history(&mut self, buf: &str) {
        let mut input = parse_input(buf.to_string());
        input.remove(0);
        for (i, item) in input.iter().enumerate() {
            if item == "-r" {
                self.append_from_file(input, i + 1);
                return;
            } else if item == "-w" {
                self.append_to_file(input, i + 1);
                return;
            }
        }
        let limit_n = if input.len() >= 1 {
            input[0].parse::<usize>().ok()
        } else {
            None
        };

        for (i, cmd) in self.commands.iter().enumerate() {
            if let Some(n) = limit_n {
                if i < self.commands.len() - n {
                    continue;
                }
            }
            println!("    {}  {}", i + 1, cmd);
        }
    }
}
