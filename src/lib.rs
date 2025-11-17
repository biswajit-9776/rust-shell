use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process;
use std::{env, io};

pub enum Command {
    Echo(String),
    Exit(i32),
    Type(String),
    Cat(String),
    Cd(String),
    Pwd,
    External(String),
}
static BUILT_IN_CMDS: [&str; 5] = ["echo", "exit", "type", "pwd", "cd"];
pub fn parse_command(s: &str) -> Result<Command, String> {
    if s.trim() == "exit"
        || s.trim() == "echo"
        || s.trim() == "type"
        || s.trim() == "cd"
        || s.trim() == "cat"
    {
        Err(format!("No argument passed to command '{}'", s.trim()))
    } else if s.starts_with("echo ") {
        let args = &s[5..];
        Ok(Command::Echo(args.trim().to_string()))
    } else if s.starts_with("exit ") {
        let args = &s[5..];
        Ok(Command::Exit(args.trim().parse::<i32>().unwrap()))
    } else if s.starts_with("type ") {
        let args = &s[5..];
        Ok(Command::Type(args.trim().to_string()))
    } else if s.starts_with("cat ") {
        let args = &s[4..];
        Ok(Command::Cat(args.trim().to_string()))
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
            if args.ends_with('\\') {
                eprint!("Statement cannot end with \\");
                return;
            }
            let mut single_quotes = false;
            let mut double_quotes = false;
            let mut escape = false;
            let mut temp = String::new();
            let mut chars = args.chars().peekable();
            let mut new_args = Vec::new();
            while let Some(ch) = chars.next() {
                if escape {
                    temp.push(ch);
                    escape = false;
                    continue;
                }
                if ch == '\\' {
                    if double_quotes {
                        match chars.peek() {
                            Some(val) => {
                                if *val == '"' || *val == '\\' || *val == '$' || *val == '`' {
                                    escape = true;
                                } else {
                                    temp.push(ch);
                                }
                            }
                            None => continue,
                        }
                    } else if single_quotes {
                        temp.push(ch);
                    } else {
                        escape = true;
                    }
                } else if ch == '"' && !single_quotes {
                    double_quotes = !double_quotes;
                } else if ch == '\'' && !double_quotes {
                    single_quotes = !single_quotes;
                } else if ch.is_whitespace() && !single_quotes && !double_quotes {
                    if !temp.is_empty() {
                        new_args.push(temp.clone());
                        temp.clear();
                    }
                    while chars.peek().map_or(false, |c| c.is_whitespace()) {
                        chars.next();
                    }
                    temp.push(ch);
                } else {
                    temp.push(ch);
                }
            }
            if !temp.is_empty() {
                new_args.push(temp);
            }
            println!("{}", new_args.concat());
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
        Command::Cat(args) => {
            let mut new_args = Vec::new();
            let mut temp = String::new();
            let mut chars = args.chars().peekable();
            let mut escape = false;
            let mut single_quotes = false;
            let mut double_quotes = false;
            while let Some(ch) = chars.next() {
                if escape {
                    temp.push(ch);
                    escape = false;
                    continue;
                }
                if ch == '\\' {
                    if double_quotes {
                        match chars.peek() {
                            Some(val) => {
                                if *val == '"' || *val == '\\' || *val == '$' || *val == '`' {
                                    escape = true;
                                } else {
                                    temp.push(ch);
                                }
                            }
                            None => continue,
                        }
                    } else if single_quotes {
                        temp.push(ch);
                    } else {
                        escape = true;
                    }
                } else if ch == '"' && !single_quotes {
                    double_quotes = !double_quotes;
                } else if ch == '\'' && !double_quotes {
                    single_quotes = !single_quotes;
                } else if ch.is_whitespace() && !single_quotes && !double_quotes {
                    if !temp.is_empty() {
                        new_args.push(temp.clone());
                        temp.clear();
                    }
                    while chars.peek().map_or(false, |c| c.is_whitespace()) {
                        chars.next();
                    }
                } else {
                    temp.push(ch);
                }
            }
            if !temp.is_empty() {
                new_args.push(temp);
            }
            match process::Command::new("cat").args(new_args).status() {
                Ok(_) => (),
                Err(err) => eprint!("{}", err),
            }
        }
        Command::Cd(args) => {
            if args == "~" {
                match env::var("HOME") {
                    Ok(path) => match env::set_current_dir(path) {
                        Ok(_) => (),
                        Err(err) => eprint!("{}", err),
                    },
                    Err(err) => {
                        eprint!("{}", err);
                    }
                };
            } else {
                match fs::canonicalize(&args) {
                    Ok(path) => match env::set_current_dir(path) {
                        Ok(_) => return,
                        Err(err) => println!("{}", err),
                    },
                    Err(err) => {
                        if err.kind() == io::ErrorKind::NotFound {
                            println!("cd: {}: No such file or directory", args);
                        } else {
                            eprint!("{}", err);
                        }
                        return;
                    }
                };
            }
        }
        Command::External(s) => {
            let mut input = s.as_str().chars();
            let mut command = String::new();
            let mut args = Vec::new();
            let mut single_quotes = false;
            let mut doule_quotes = false;
            match input.next() {
                Some(ch) => {
                    if ch == '\'' {
                        command.push(ch);
                        single_quotes = !single_quotes;
                        while single_quotes {
                            match input.next() {
                                Some('\'') => {
                                    single_quotes = !single_quotes;
                                    command.push(ch);
                                }
                                Some(ch) => command.push(ch),
                                None => break,
                            }
                        }
                    } else if ch == '"' {
                        command.push(ch);
                        doule_quotes = !doule_quotes;
                        while doule_quotes {
                            match input.next() {
                                Some('"') => {
                                    doule_quotes = !doule_quotes;
                                    command.push(ch);
                                },
                                Some(ch) => command.push(ch),
                                None => break,
                            }
                        }
                    } else {
                        command.push(ch);
                        while let Some(ch) = input.next() {
                            if ch == ' ' {
                                break;
                            }
                            command.push(ch);
                        }
                        let mut temp = String::new();
                        while let Some(ch) = input.next() {
                            if ch == ' ' {
                                args.push(temp.clone());
                                temp.clear();
                            } else {
                            }
                        }
                    }
                }
                None => return,
            }
            for path in env::split_paths(&env::var_os("PATH").unwrap_or_default()) {
                if fs::metadata(path.join(command.as_str()))
                    .map(|metadata| metadata.permissions().mode() & 0o111 != 0)
                    .unwrap_or(false)
                {
                    match process::Command::new(command.as_str()).args(args).status() {
                        Ok(_) => return,
                        Err(err) => {
                            if err.kind() == io::ErrorKind::NotFound {
                                println!("{}: command not found", command);
                            } else {
                                eprintln!("{err}")
                            }
                        }
                    }
                    return;
                }
            }
            println!("{}: command not found", command)
        }
    }
}
