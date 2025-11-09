use std::env;
use std::fs;
use std::process;

pub enum Command {
    Echo(String),
    Exit(i32),
    Type(String),
    Unknown(String),
}
static built_in_commands: [&str; 3] = ["echo", "exit", "type"];
pub fn parse_command(s: &str) -> Result<Command, String> {
    if s.trim() == "exit" || s.trim() == "echo" || s.trim() == "type" {
        Err(format!("No argument passed to command '{}'", s.trim()))
    } else if s.starts_with("echo ") {
        let args = &s[5..];
        Ok(Command::Echo(args.to_string()))
    } else if s.starts_with("exit ") {
        let args = &s[5..];
        Ok(Command::Exit(args.trim().parse::<i32>().unwrap()))
    } else if s.starts_with("type ") {
        let args = &s[5..];
        Ok(Command::Type(args.trim().to_string()))
    } else {
        Err(format!("{}: command not found", s.trim()))
    }
}

pub fn exceute_command(command: Command) {
    match command {
        Command::Echo(args) => {
            print!("{}", args)
        }
        Command::Exit(args) => {
            process::exit(args);
        }
        Command::Type(s) => {
            for cmds in built_in_commands {
                if s.as_str() == cmds {
                    println!("{} is a shell builtin", s);
                    return;
                }
            }
            for path in env::var("PATH").unwrap().split(':') {
                if present_in_dir(path, &s) {
                    println!("{} is {}/{}", s, path, s);
                    return;
                }
            }
            println!("{}: not found", s)
        }
        Command::Unknown(s) => {
            println!("{}: command not found", s)
        }
    }
}

pub fn present_in_dir(path: &str, exec: &str) -> bool {
    match fs::metadata(format!("{}/{}", path, exec)) {
        Ok(_) => return true,
        Err(_) => return false,
    }
}
