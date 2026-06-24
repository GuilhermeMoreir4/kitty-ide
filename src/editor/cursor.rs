pub struct Cursor {
    pub row: usize,
    pub col: usize,
}

impl Cursor {
    pub fn new() -> Self {
        Self { row: 0, col: 0 }
    }

    pub fn move_up(&mut self, _line_count: usize, line_len: impl Fn(usize) -> usize) {
        if self.row > 0 {
            self.row -= 1;
            self.clamp_col(line_len(self.row));
        }
    }

    pub fn move_down(&mut self, line_count: usize, line_len: impl Fn(usize) -> usize) {
        if self.row + 1 < line_count {
            self.row += 1;
            self.clamp_col(line_len(self.row));
        }
    }

    pub fn move_left(&mut self, line_len: impl Fn(usize) -> usize) {
        if self.col > 0 {
            self.col -= 1;
        } else if self.row > 0 {
            self.row -= 1;
            self.col = line_len(self.row);
        }
    }

    pub fn move_right(&mut self, line_count: usize, line_len: impl Fn(usize) -> usize) {
        let len = line_len(self.row);
        if self.col < len {
            self.col += 1;
        } else if self.row + 1 < line_count {
            self.row += 1;
            self.col = 0;
        }
    }

    pub fn clamp_col(&mut self, max_col: usize) {
        if self.col > max_col {
            self.col = max_col;
        }
    }
}
