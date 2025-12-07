use std::sync::Arc;

use shelllib::{parse_input, Command};

pub struct History {
    pub commands: Vec<String>,
}

impl History {
    pub fn new() -> Self {
        History { commands: vec![] }
    }
    pub fn history(&mut self, buf: &str) {
        let input: Vec<&str> = buf.split(" ").collect();
        let limit_n = if input.len() > 1 { 
            input[1].parse::<usize>().ok() 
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
