pub struct History {
    pub commands: Vec<String>,
}

impl History {
    pub fn new() -> Self {
        History { commands: vec![] }
    }
    pub fn history(&self) {
        let mut index = 0;
        for cmd in self.commands.iter() {
            println!("    {}  {}", index + 1, cmd);
            index += 1;
        }
        println!("    {}  history", index + 1)
    }
}
