use std::process;

pub enum  Command {
    Echo(String, String),
    Exit(String, i32),
    Unknown(String)
}
pub fn parse_command(s: &str) -> Result<Command, String> {
    if s.trim() == "exit" || s.trim() == "echo" {
        Err(format!("No argument passed to command '{}'", s.trim()))
    } else if s.starts_with("echo ") {
        let args = &s[5..];
        Ok(Command::Echo(s.to_string(), args.to_string()))
    } else if s.starts_with("exit ") {
        let args = &s[5..];
        Ok(Command::Exit(s.to_string(), args.trim().parse::<i32>().unwrap()))
    } else {
        Err(format!("{}: command not found", s.trim()))
    }
}

pub fn exceute_command(command: Command) {
    match command {
        Command::Echo(s, args) => {print!("{}",args)},
        Command::Exit(s, args) => {
            process::exit(args);
        },
        Command::Unknown(s) => {println!("{}: command not found", s)}

    }
}