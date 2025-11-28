use rustyline::{
    completion::{ Completer, Pair},
    error::ReadlineError,
    highlight::Highlighter,
    hint::Hinter,
    validate::{ValidationContext, ValidationResult, Validator},
    Context, Helper,
};
use shelllib::BUILT_IN_CMDS;
use std::{borrow::Cow, env, fs, os::unix::fs::PermissionsExt};

pub struct ShellCompleter {
    builtins: Vec<String>,
}
impl ShellCompleter {
    pub fn new() -> Self {
        ShellCompleter { builtins: vec![] }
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

        let mut matches = Vec::new();
        let current_input = &line[..pos];
        for cmd in candidates {
            if cmd.starts_with(current_input) {
                matches.push(Pair {
                    display: format!("{} ", cmd),
                    replacement: format!("{} ", cmd),
                });
            }
        }
        Ok((0, matches))
    }
}
