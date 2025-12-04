use rustyline::{
    completion::{Candidate, Completer, Pair},
    error::ReadlineError,
    highlight::Highlighter,
    hint::Hinter,
    validate::{ValidationContext, ValidationResult, Validator},
    Context, Helper,
};
use shelllib::BUILT_IN_CMDS;
use std::{
    borrow::Cow,
    cell::RefCell,
    env, fs,
    io::{stdout, Write},
    os::unix::fs::PermissionsExt,
    rc::Rc,
};

pub struct State {
    last_tab: String,
    last_tab_count: u8,
}
pub struct ShellCompleter {
    builtins: Vec<String>,
    state: Rc<RefCell<State>>,
}
impl ShellCompleter {
    pub fn new() -> Self {
        let mut candidates: Vec<String> = BUILT_IN_CMDS.iter().map(|&s| s.to_string()).collect();
        for path in env::split_paths(&env::var_os("PATH").unwrap_or_default()) {
            if let Ok(cmd) = fs::read_dir(path) {
                cmd.filter_map(Result::ok)
                    .filter(|c| c.metadata().unwrap().permissions().mode() & 0o111 != 0)
                    .for_each(|entry| {
                        if let Some(file) = entry.path().file_name() {
                            if let Some(file_name) = file.to_str() {
                                candidates.push(file_name.to_string());
                            }
                        }
                    });
            }
        }
        let mut candidates: Vec<String> = candidates.into_iter().collect();
        candidates.sort();
        candidates.dedup();
        ShellCompleter {
            builtins: candidates,
            state: Rc::new(RefCell::new(State {
                last_tab: String::new(),
                last_tab_count: 0,
            })),
        }
    }
}
impl Helper for ShellCompleter {}
impl Hinter for ShellCompleter {
    type Hint = String;

    fn hint(&self, _line: &str, _pos: usize, _ctx: &Context<'_>) -> Option<Self::Hint> {
        None
    }
}
impl Highlighter for ShellCompleter {
    fn highlight_hint<'h>(&self, hint: &'h str) -> Cow<'h, str> {
        Cow::Borrowed(hint)
    }
}
impl Validator for ShellCompleter {
    fn validate(&self, _ctx: &mut ValidationContext) -> Result<ValidationResult, ReadlineError> {
        // No validation rules implemented yet
        Ok(ValidationResult::Valid(None))
    }
}
impl Completer for ShellCompleter {
    type Candidate = Pair;
    fn complete(
        &self, // FIXME should be `&mut self`
        line: &str,
        pos: usize,
        ctx: &rustyline::Context<'_>,
    ) -> rustyline::Result<(usize, Vec<Self::Candidate>)> {
        let candidates: Vec<String> = self
            .builtins
            .clone()
            .into_iter()
            .filter(|path| path.starts_with(line))
            .collect();

        let mut state = self.state.borrow_mut();
        state.last_tab_count += 1;
        if candidates.len() == 1 {
            let candidate = candidates[0].clone();
            return Ok((
                0,
                vec![Pair {
                    display: format!("{} ", candidate),
                    replacement: format!("{} ", candidate),
                }],
            ));
        } else if candidates.len() >= 2 {
            let mut possible_output = candidates[0].clone();
            for candidate in &candidates[1..] {
                while !candidate.starts_with(&possible_output) {
                    possible_output.pop();
                }
            }
            if possible_output.len() > line.len() {
                return Ok((
                    0,
                    vec![Pair {
                        display: format!("{}", possible_output),
                        replacement: format!("{}", possible_output),
                    }],
                ));
            }
            if state.last_tab_count == 1 {
                print!("\x07");
                stdout().flush().unwrap();
            } else if state.last_tab_count == 2 {
                state.last_tab_count = 0;
                println!();
                print!("{}\n", candidates.join("  "));
                print!("$ {}", line);
                stdout().flush().unwrap();
            }
        }
        return Ok((0, vec![]));
    }
}
