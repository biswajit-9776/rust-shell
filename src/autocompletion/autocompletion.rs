use std::borrow::Cow;

use rustyline::{
    Context, Helper, completion::{Completer, Pair}, error::ReadlineError, highlight::Highlighter, hint::Hinter, validate::{ValidationContext, ValidationResult, Validator}
};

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
        let candidtes = ["echo", "exit"];
        let mut matches = Vec::new();
        let current_input = &line[..pos];
        for cmd in &candidtes {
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
