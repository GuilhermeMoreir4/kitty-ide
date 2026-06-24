use std::fs;
use std::path::{Path, PathBuf};

pub struct TreeNode {
    pub path: PathBuf,
    pub name: String,
    pub is_dir: bool,
    pub depth: usize,
    pub expanded: bool,
}

pub struct FileTree {
    pub root: PathBuf,
    pub nodes: Vec<TreeNode>,
    pub selected: usize,
}

impl FileTree {
    pub fn new(root: PathBuf) -> Self {
        let mut tree = Self { root: root.clone(), nodes: Vec::new(), selected: 0 };
        tree.read_dir_into(&root, 0);
        tree
    }

    fn sorted_entries(path: &Path) -> Vec<fs::DirEntry> {
        let Ok(rd) = fs::read_dir(path) else { return Vec::new() };
        let mut entries: Vec<_> = rd.flatten().collect();
        entries.sort_by(|a, b| {
            let ad = a.file_type().map(|t| t.is_dir()).unwrap_or(false);
            let bd = b.file_type().map(|t| t.is_dir()).unwrap_or(false);
            bd.cmp(&ad).then(a.file_name().cmp(&b.file_name()))
        });
        entries
    }

    fn read_dir_into(&mut self, path: &Path, depth: usize) {
        for e in Self::sorted_entries(path) {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with('.') {
                continue;
            }
            let is_dir = e.file_type().map(|t| t.is_dir()).unwrap_or(false);
            self.nodes.push(TreeNode { path: e.path(), name, is_dir, depth, expanded: false });
        }
    }

    pub fn toggle_selected(&mut self) {
        let Some(node) = self.nodes.get(self.selected) else { return };
        if !node.is_dir {
            return;
        }
        if node.expanded {
            self.collapse(self.selected);
        } else {
            self.expand(self.selected);
        }
    }

    fn expand(&mut self, idx: usize) {
        self.nodes[idx].expanded = true;
        let path = self.nodes[idx].path.clone();
        let depth = self.nodes[idx].depth + 1;
        let children: Vec<TreeNode> = Self::sorted_entries(&path)
            .into_iter()
            .filter_map(|e| {
                let name = e.file_name().to_string_lossy().to_string();
                if name.starts_with('.') {
                    return None;
                }
                let is_dir = e.file_type().map(|t| t.is_dir()).unwrap_or(false);
                Some(TreeNode { path: e.path(), name, is_dir, depth, expanded: false })
            })
            .collect();
        for (i, child) in children.into_iter().enumerate() {
            self.nodes.insert(idx + 1 + i, child);
        }
    }

    fn collapse(&mut self, idx: usize) {
        self.nodes[idx].expanded = false;
        let depth = self.nodes[idx].depth;
        let end = (idx + 1..self.nodes.len())
            .find(|&i| self.nodes[i].depth <= depth)
            .unwrap_or(self.nodes.len());
        self.nodes.drain(idx + 1..end);
    }

    pub fn move_up(&mut self) {
        if self.selected > 0 {
            self.selected -= 1;
        }
    }

    pub fn move_down(&mut self) {
        if self.selected + 1 < self.nodes.len() {
            self.selected += 1;
        }
    }

    pub fn selected_file(&self) -> Option<&Path> {
        let node = self.nodes.get(self.selected)?;
        if node.is_dir { None } else { Some(&node.path) }
    }

    pub fn root_name(&self) -> &str {
        self.root.file_name().and_then(|n| n.to_str()).unwrap_or(".")
    }
}
