pub enum Redirect {
    Stdout(String),
    Stderr(String),
    StdoutAppend(String),
    StderrAppend(String),
}
pub struct Args {
    pub flags: Vec<String>,
    pub args: Vec<String>,
    redirect: Option<Redirect>,
    target: String,
}
pub fn redirect(command: String, args: Vec<String>) -> (Args, Option<Redirect>) {
    let mut output_file = None;
    let mut parsed_input = Args {
        flags: Vec::new(),
        args: Vec::new(),
        redirect: None,
        target: String::new(),
    };
    let mut i = 0;
    while i < args.len() {
        if args[i] == ">" || args[i] == "1>" {
            if i + 1 < args.len() {
                let file = args[i + 1].clone();
                if !parsed_input.args.is_empty() {
                    output_file = Some(Redirect::Stdout(file));
                }
            }
            i += 2;
        } else if args[i] == "1>>" || args[i] == ">>" {
            if i + 1 < args.len() {
                let file = args[i + 1].clone();
                if !parsed_input.args.is_empty() {
                    output_file = Some(Redirect::StdoutAppend(file));
                }
            }
            i += 2;
        } else if args[i] == "2>" {
            if i + 1 < args.len() {
                let file = args[i + 1].clone();
                if !parsed_input.args.is_empty() {
                    output_file = Some(Redirect::Stderr(file));
                }
            }

            i += 2;
        } else if args[i] == "2>>" {
            if i + 1 < args.len() {
                let file = args[i + 1].clone();
                if !parsed_input.args.is_empty() {
                    output_file = Some(Redirect::StderrAppend(file));
                }
            }
            i += 2;
        } else if args[i].starts_with("-") {
            parsed_input.flags.push(args[i].clone());
            i += 1;
        } else {
            parsed_input.args.push(args[i].clone());
            i += 1;
        }
    }
    if command != "echo" && command != "ls" && command != "cat" {
        output_file = None;
    }
    (parsed_input, output_file)
}
