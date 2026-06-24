use std::fs;
use std::path::{Path, PathBuf};

pub struct Buffer {
    lines: Vec<String>,
    pub file_path: Option<PathBuf>,
    pub modified: bool,
}

impl Buffer {
    pub fn new() -> Self {
        Self {
            lines: vec![String::new()],
            file_path: None,
            modified: false,
        }
    }

    pub fn from_file(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let content = fs::read_to_string(path)?;
        let lines: Vec<String> = if content.is_empty() {
            vec![String::new()]
        } else {
            content.lines().map(|l| l.to_string()).collect()
        };
        Ok(Self {
            lines,
            file_path: Some(path.to_path_buf()),
            modified: false,
        })
    }

    pub fn save(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let path = self.file_path.as_ref().ok_or("no file path set")?;
        let content = self.lines.join("\n");
        fs::write(path, content)?;
        self.modified = false;
        Ok(())
    }

    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    pub fn line(&self, row: usize) -> &str {
        self.lines.get(row).map(|s| s.as_str()).unwrap_or("")
    }

    pub fn line_len(&self, row: usize) -> usize {
        self.lines.get(row).map(|l| l.chars().count()).unwrap_or(0)
    }

    pub fn insert_char(&mut self, row: usize, col: usize, ch: char) {
        if row >= self.lines.len() {
            return;
        }
        let line = &mut self.lines[row];
        let byte_idx = char_to_byte_idx(line, col);
        line.insert(byte_idx, ch);
        self.modified = true;
    }

    pub fn delete_char(&mut self, row: usize, col: usize) -> bool {
        if row >= self.lines.len() || col == 0 {
            return false;
        }
        let line = &mut self.lines[row];
        let col = col.min(line.chars().count());
        let byte_end = char_to_byte_idx(line, col);
        let byte_start = line[..byte_end]
            .char_indices()
            .next_back()
            .map(|(i, _)| i)
            .unwrap_or(0);
        line.remove(byte_start);
        self.modified = true;
        true
    }

    pub fn insert_newline(&mut self, row: usize, col: usize) {
        if row >= self.lines.len() {
            return;
        }
        let line = self.lines[row].clone();
        let byte_idx = char_to_byte_idx(&line, col);
        let tail = line[byte_idx..].to_string();
        self.lines[row].truncate(byte_idx);
        self.lines.insert(row + 1, tail);
        self.modified = true;
    }

    // Joins line `row` with the line above it (used on backspace at col 0)
    pub fn delete_line_break(&mut self, row: usize) -> usize {
        if row == 0 || row >= self.lines.len() {
            return 0;
        }
        let col = self.lines[row - 1].chars().count();
        let tail = self.lines.remove(row);
        self.lines[row - 1].push_str(&tail);
        self.modified = true;
        col
    }

    pub fn file_name(&self) -> &str {
        self.file_path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("[no name]")
    }
}

fn char_to_byte_idx(s: &str, char_idx: usize) -> usize {
    s.char_indices()
        .nth(char_idx)
        .map(|(b, _)| b)
        .unwrap_or(s.len())
}
