use std::fs::{self, OpenOptions};
use std::io::{Write};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{self, Stdio};
use std::{env, io };

mod redirect;
use os_pipe::pipe;
use redirect::*;

pub enum Command {
    Echo(String),
    Exit(),
    Type(String),
    Cat(String),
    Cd(String),
    Pwd,
    Pipe(String),
    External(String),
}

pub static BUILT_IN_CMDS: [&str; 5] = ["echo", "exit", "type", "pwd", "cd"];
pub fn parse_command(s: &str) -> Result<Command, String> {
    if s.trim() == "echo" || s.trim() == "type" || s.trim() == "cd" || s.trim() == "cat" {
        Err(format!("No argument passed to command '{}'", s.trim()))
    } else if s.contains('|') {
        Ok(Command::Pipe(s.to_string()))
    } else if s.starts_with("echo ") {
        let args = &s[5..];
        Ok(Command::Echo(args.trim().to_string()))
    } else if s.starts_with("exit") {
        Ok(Command::Exit())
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

pub fn is_builtin(cmd: &str) -> bool {
    BUILT_IN_CMDS.contains(&cmd)
}
pub fn parse_input(args: String) -> Vec<String> {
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
        } else if ch == '|' {
        } else {
            temp.push(ch);
        }
    }
    if !temp.is_empty() {
        new_args.push(temp.clone());
    }
    new_args
}

pub fn exceute_command(command: Command) {
    match command {
        Command::Echo(args) => {
            if args.ends_with('\\') {
                eprint!("Statement cannot end with \\");
                return;
            }
            let new_args = parse_input(args);
            let (parsed_input, redirect) = redirect(String::from("echo"), new_args);
            let mut output_text = parsed_input.args.join(" ");
            if let Some(path) = redirect {
                if let Some(ch) = output_text.pop() {
                    if ch != '\n' {
                        output_text.push(ch);
                        output_text.push('\n');
                    }
                }
                match path {
                    Redirect::Stdout(file_path) => {
                        let mut file = fs::File::create(file_path).unwrap();
                        file.write(output_text.clone().as_bytes())
                            .expect("Cannot write to the input file");
                    }
                    Redirect::Stderr(file_path) => {
                        fs::File::create(file_path).unwrap();
                        print!("{}", output_text);
                    }
                    Redirect::StdoutAppend(file_path) => {
                        let mut file = OpenOptions::new()
                            .write(true)
                            .append(true)
                            .create(true)
                            .open(&file_path)
                            .unwrap();
                        file.write_all(output_text.as_bytes()).unwrap();
                    }
                    Redirect::StderrAppend(file_path) => {
                        OpenOptions::new()
                            .write(true)
                            .append(true)
                            .create(true)
                            .open(&file_path)
                            .unwrap();
                        print!("{}", output_text);
                    }
                }
            } else {
                println!("{}", output_text);
            }
        }
        Command::Exit() => {
            process::exit(0);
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
            let new_args = parse_input(args);
            let (parsed_input, redirect) = redirect(String::from("cat"), new_args);
            let cmd_args: Vec<String> = parsed_input
                .flags
                .into_iter()
                .chain(parsed_input.args.clone())
                .collect();

            match redirect {
                Some(path) => {
                    let output = process::Command::new("cat")
                        .args(&cmd_args)
                        .output()
                        .unwrap();
                    match path {
                        Redirect::Stdout(file_path) => {
                            for arg in &parsed_input.args {
                                if !Path::new(arg).exists() {
                                    println!("cat: {}: No such file or directory", arg);
                                }
                            }
                            fs::write(&file_path, output.stdout)
                                .expect("Cannot write to the input file");
                        }
                        Redirect::Stderr(file_path) => {
                            let mut file = OpenOptions::new()
                                .write(true)
                                .append(true)
                                .create(true)
                                .open(&file_path)
                                .unwrap();
                            for arg in &parsed_input.args {
                                if !Path::new(arg).exists() {
                                    file.write_all(
                                        format!("cat: {}: No such file or directory\n", arg)
                                            .as_bytes(),
                                    )
                                    .unwrap();
                                } else {
                                    print!("{}", String::from_utf8_lossy(&output.stdout));
                                }
                            }
                        }
                        Redirect::StdoutAppend(file_path) => {
                            let mut file = OpenOptions::new()
                                .write(true)
                                .append(true)
                                .create(true)
                                .open(&file_path)
                                .unwrap();
                            for arg in &parsed_input.args {
                                if !Path::new(arg).exists() {
                                    println!("cat: {}: No such file or directory", arg);
                                } else {
                                    file.write_all(output.stdout.as_slice()).unwrap();
                                }
                            }
                        }
                        Redirect::StderrAppend(file_path) => {
                            let mut file = OpenOptions::new()
                                .write(true)
                                .append(true)
                                .create(true)
                                .open(&file_path)
                                .unwrap();
                            for arg in &parsed_input.args {
                                if !Path::new(arg).exists() {
                                    file.write_all(
                                        format!("cat: {}: No such file or directory\n", arg)
                                            .as_bytes(),
                                    )
                                    .unwrap();
                                } else {
                                    print!("{}", String::from_utf8_lossy(&output.stdout));
                                }
                            }
                        }
                    }
                }
                None => match process::Command::new("cat").args(cmd_args).status() {
                    Ok(_) => {}
                    Err(err) => eprint!("{}", err),
                },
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
        Command::Pipe(s) => {
            let commands: Vec<&str> = s.split('|').collect();
            // if commands.len() < 2 {
            //     eprint!("Piped instructions must be passed two commands");
            //     return;
            // }
            // let first = commands[0];
            // let second = commands[1];
            // let first_cmd = shell_words::split(first).unwrap();
            // let second_cmd = shell_words::split(second).unwrap();

            // let mut first_child;
            // let mut second_child;
            // if first_cmd.len() > 1 {
            //     first_child = process::Command::new(&first_cmd[0])
            //         .args(&first_cmd[1..])
            //         .stdout(Stdio::piped())
            //         .spawn()
            //         .unwrap();
            // } else {
            //     first_child = process::Command::new(&first_cmd[0])
            //         .stdout(Stdio::piped())
            //         .spawn()
            //         .unwrap();
            // }
            // let first_stdout = first_child.stdout.take();

            // match first_stdout {
            //     Some(stdout) => {
            //         if is_builtin(&second_cmd[0]) {
            //             match parse_command(&second_cmd.join(" ")) {
            //                 Ok(command) => exceute_command(command),
            //                 Err(err) => print!("{}", err),
            //             }
            //             return;
            //         }
            //         second_child = process::Command::new(&second_cmd[0])
            //             .args(&second_cmd[1..])
            //             .stdin(stdout)
            //             .stdout(Stdio::piped())
            //             .spawn()
            //             .unwrap();
            //     }
            //     None => {
            //         second_child = process::Command::new(&second_cmd[0])
            //             .args(&second_cmd[1..])
            //             .stdout(Stdio::piped())
            //             .spawn()
            //             .unwrap();
            //     }
            // }

            // let output = second_child.wait_with_output().unwrap();
            // let _ = first_child.kill();
            // let _ = first_child.wait();
            // print!("{}", String::from_utf8_lossy(&output.stdout));
            // if !output.stdout.is_empty() && !output.stdout.ends_with(b"\n") {
            //     println!();
            // }
            let mut children = Vec::new();
            let mut prev_reader = None;

            for (i, &cmd) in commands.iter().enumerate() {
                let is_last = i == commands.len() - 1;
                let cmd = shell_words::split(cmd).unwrap();
                if !is_last {
                    let (reader, writer) = pipe().unwrap();
                    let child = if let Some(r) = prev_reader.take() {
                        process::Command::new(&cmd[0])
                            .args(&cmd[1..])
                            .stdin(Stdio::from(r))
                            .stdout(Stdio::from(writer))
                            .spawn()
                    } else {
                        process::Command::new(&cmd[0])
                            .args(&cmd[1..])
                            .stdout(Stdio::from(writer))
                            .spawn()
                    };
                    prev_reader = Some(reader);
                    children.push(child);
                } else {
                    // last: stdin from prev_reader (if any), stdout to terminal
                    let child = if let Some(r) = prev_reader.take() {
                        process::Command::new(&cmd[0])
                            .args(&cmd[1..])
                            .stdin(Stdio::from(r))
                            .spawn()
                    } else {
                        process::Command::new(&cmd[0]).args(&cmd[1..]).spawn()
                    };
                    children.push(child);
                }
            }

            for c in children {
                let _ = c.unwrap().wait();
            }
        }
        Command::External(s) => {
            let mut input = parse_input(s);
            let command = input.remove(0);
            let (parsed_input, file) = redirect(command.clone(), input);
            let args: Vec<String> = parsed_input
                .flags
                .into_iter()
                .chain(parsed_input.args.clone())
                .collect();
            match file {
                Some(path) => match path {
                    Redirect::Stdout(file_path) => {
                        let mut file = OpenOptions::new()
                            .write(true)
                            .append(true)
                            .create(true)
                            .open(&file_path)
                            .unwrap();
                        match process::Command::new(&command).args(&args).output() {
                            Ok(mut output) => {
                                if output.stdout.last() != Some(&b'\n') {
                                    output.stdout.push(b'\n');
                                }
                                if output.stderr.is_empty() {
                                    file.write(output.stdout.as_slice()).unwrap();
                                } else {
                                    println!(
                                        "{}: {}: No such file or directory",
                                        command, parsed_input.args[0]
                                    );
                                }
                            }
                            Err(err) => {
                                if err.kind() == io::ErrorKind::NotFound {
                                    println!("{}", err);
                                    return;
                                }
                            }
                        }
                    }
                    Redirect::Stderr(file_path) => {
                        let mut file = OpenOptions::new()
                            .write(true)
                            .append(true)
                            .create(true)
                            .open(&file_path)
                            .unwrap();
                        match process::Command::new(&command).args(&args).output() {
                            Ok(output) => {
                                if output.stderr.is_empty() {
                                    print!("{}", String::from_utf8_lossy(&output.stdout));
                                } else {
                                    file.write(
                                        format!(
                                            "{}: {}: No such file or directory\n",
                                            command, parsed_input.args[0]
                                        )
                                        .as_bytes(),
                                    )
                                    .unwrap();
                                }
                            }
                            Err(err) => {
                                file.write(format!("{}", err).as_bytes()).unwrap();
                                return;
                            }
                        };
                    }
                    Redirect::StdoutAppend(file_path) => {
                        let mut file = OpenOptions::new()
                            .write(true)
                            .append(true)
                            .create(true)
                            .open(&file_path)
                            .unwrap();
                        match process::Command::new(&command).args(&args).output() {
                            Ok(mut output) => {
                                if output.stdout.last() != Some(&b'\n') {
                                    output.stdout.push(b'\n');
                                }
                                if output.stderr.is_empty() {
                                    file.write_all(output.stdout.as_slice()).unwrap();
                                } else {
                                    println!(
                                        "{}: {}: No such file or directory",
                                        command, parsed_input.args[0]
                                    );
                                }
                            }
                            Err(err) => {
                                if err.kind() == io::ErrorKind::NotFound {
                                    println!("{}", err);
                                    return;
                                }
                            }
                        }
                    }
                    Redirect::StderrAppend(file_path) => {
                        let mut file = OpenOptions::new()
                            .write(true)
                            .append(true)
                            .create(true)
                            .open(&file_path)
                            .unwrap();
                        match process::Command::new(&command).args(&args).output() {
                            Ok(output) => {
                                if output.stderr.is_empty() {
                                    print!("{}", String::from_utf8_lossy(&output.stdout));
                                } else {
                                    file.write_all(
                                        format!(
                                            "{}: {}: No such file or directory \n",
                                            command, parsed_input.args[0]
                                        )
                                        .as_bytes(),
                                    )
                                    .unwrap();
                                }
                            }
                            Err(err) => {
                                let mut file = OpenOptions::new()
                                    .write(true)
                                    .append(true)
                                    .create(true)
                                    .open(&file_path)
                                    .unwrap();
                                file.write_all(format!("{}", err).as_bytes()).unwrap();
                                return;
                            }
                        }
                    }
                },
                None => {
                    for path in env::split_paths(&env::var_os("PATH").unwrap_or_default()) {
                        if fs::metadata(path.join(command.as_str()))
                            .map(|metadata| metadata.permissions().mode() & 0o111 != 0)
                            .unwrap_or(false)
                        {
                            process::Command::new(command.as_str())
                                .args(args)
                                .status()
                                .unwrap();
                            return;
                        }
                    }
                    println!("{}: command not found", command)
                }
            }
        }
    }
}
