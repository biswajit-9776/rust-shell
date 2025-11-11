use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process;

pub enum Command {
    Echo(String),
    Exit(i32),
    Type(String),
    Pwd,
    External(String),
}
static BUILT_IN_CMDS: [&str; 4] = ["echo", "exit", "type", "pwd"];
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
    } else if s.trim() == "pwd" {
        Ok(Command::Pwd)
    } else {
        Ok(Command::External(s.trim().to_string()))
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
            for cmds in BUILT_IN_CMDS {
                if s.as_str() == cmds {
                    println!("{} is a shell builtin", s);
                    return;
                }
            }
            for path in env::var("PATH").unwrap().split(':') {
                if fs::metadata(format!("{}/{}", path, s))
                    .map(|metadata| metadata.permissions().mode() & 0o111 != 0)
                    .unwrap_or(false)
                {
                    println!("{} is {}/{}", s, path, s);
                    return;
                }
            }
            println!("{}: not found", s)
        }
        Command::Pwd => {
            let path = env::current_dir().unwrap();
            println!("{}", path.display());
        }
        Command::External(s) => {
            let mut input = s.as_str().split_whitespace();
            let command = match input.next() {
                Some(cmd) => cmd,
                None => return,
            };
            let args: Vec<&str> = input.collect();
            for path in env::split_paths(&env::var_os("PATH").unwrap_or_default()) {
                if fs::metadata(path.join(command))
                    .map(|metadata| metadata.permissions().mode() & 0o111 != 0)
                    .unwrap_or(false)
                {
                    process::Command::new(command).args(args).status().unwrap();
                    return;
                }
            }

            println!("{}: command not found", s)
        }
    }
}
