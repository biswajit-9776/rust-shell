pub struct History {
    pub commands: Vec<String>,
}

impl History {
    pub fn new() -> Self {
        History { commands: vec![] }
    }
    pub fn history(&self) {
        for input in self.commands.iter() {
            let parsed_input: Vec<&str> = input.split(' ').collect();
            let cmd = parsed_input[0];
            println!("{}", cmd);
        }
    }
}
