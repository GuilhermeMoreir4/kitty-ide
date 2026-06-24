pub struct PaletteCommand {
    pub name: &'static str,
    pub description: &'static str,
}

pub const COMMANDS: &[PaletteCommand] = &[
    PaletteCommand { name: "save",            description: "Save current file" },
    PaletteCommand { name: "new-file",        description: "New empty buffer" },
    PaletteCommand { name: "toggle-explorer", description: "Show/hide file explorer" },
    PaletteCommand { name: "toggle-terminal", description: "Show/hide terminal" },
    PaletteCommand { name: "focus-editor",    description: "Move focus to editor" },
    PaletteCommand { name: "focus-explorer",  description: "Move focus to explorer" },
    PaletteCommand { name: "focus-terminal",  description: "Move focus to terminal" },
    PaletteCommand { name: "quit",            description: "Quit the editor" },
];

pub struct PaletteState {
    pub query: String,
    pub selected: usize,
    pub results: Vec<usize>,
}

impl PaletteState {
    pub fn new() -> Self {
        let mut s = Self { query: String::new(), selected: 0, results: Vec::new() };
        s.filter();
        s
    }

    pub fn insert_char(&mut self, ch: char) {
        self.query.push(ch);
        self.filter();
        self.selected = 0;
    }

    pub fn delete_char(&mut self) {
        self.query.pop();
        self.filter();
        self.selected = 0;
    }

    pub fn move_up(&mut self) {
        if self.selected > 0 {
            self.selected -= 1;
        }
    }

    pub fn move_down(&mut self) {
        if self.selected + 1 < self.results.len() {
            self.selected += 1;
        }
    }

    pub fn selected_command(&self) -> Option<&'static str> {
        self.results.get(self.selected).map(|&i| COMMANDS[i].name)
    }

    fn filter(&mut self) {
        let q = self.query.to_lowercase();
        self.results = COMMANDS
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                q.is_empty()
                    || c.name.contains(&*q)
                    || c.description.to_lowercase().contains(&*q)
            })
            .map(|(i, _)| i)
            .collect();
    }
}
