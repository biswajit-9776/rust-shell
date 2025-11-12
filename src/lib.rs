use std::env;
use std::ffi::OsStr;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process;

pub enum Command {
    Echo(String),
    Exit(i32),
    Type(String),
    Cd(String),
    Pwd,
    External(String),
}
static BUILT_IN_CMDS: [&str; 5] = ["echo", "exit", "type", "pwd", "cd"];
pub fn parse_command(s: &str) -> Result<Command, String> {
    if s.trim() == "exit" || s.trim() == "echo" || s.trim() == "type" || s.trim() == "cd" {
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
    } else if s.starts_with("cd ") {
        let args = &s[3..];
        Ok(Command::Cd(args.trim().to_string()))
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
        Command::Cd(mut args) => {
            let current_dir = env::current_dir().expect("Cannot fetch current working directory");
            let mut paths: Vec<&std::ffi::OsStr> = current_dir.iter().collect();
            let mut new_path = PathBuf::new();
            if args.is_empty() {
                return;
            } else if args.starts_with("./"){
                args = args.strip_prefix("./").unwrap().to_string();
                paths.push(OsStr::new(&args));
                for path in paths {
                    new_path.push(path);
                }
            } else if args.starts_with("../") {
                while args.starts_with("../") {
                    args = args.strip_prefix("../").unwrap().to_string();
                    paths.pop();
                }
                paths.push(OsStr::new(&args));
                for path in paths {
                    new_path.push(path);
                }
            } else {
                new_path.push(&args);
            }
            match env::set_current_dir(new_path) {
                Ok(_) => return,
                Err(_) => println!("cd: {}: No such file or directory", args),
            }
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
