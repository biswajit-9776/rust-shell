pub struct History {
    pub commands: Vec<String>,
}

impl History {
    pub fn new() -> Self {
        History { commands: vec![] }
    }
    pub fn history(&self) {
        for (i, cmd) in self.commands.iter().enumerate() {
            println!("    {}  {}", i, cmd);
        }
    }
}
