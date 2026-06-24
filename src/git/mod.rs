use std::process::Command;

pub struct GitStatus {
    pub branch: String,
    pub added: usize,
    pub modified: usize,
    pub deleted: usize,
}

impl GitStatus {
    pub fn read() -> Option<Self> {
        let branch = Command::new("git")
            .args(["rev-parse", "--abbrev-ref", "HEAD"])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())?;

        let out = Command::new("git")
            .args(["status", "--porcelain"])
            .output()
            .ok()
            .filter(|o| o.status.success())?;

        let text = String::from_utf8_lossy(&out.stdout);
        let (mut added, mut modified, mut deleted) = (0, 0, 0);
        for line in text.lines() {
            if line.len() < 2 {
                continue;
            }
            match &line[..2] {
                "??" | "A " | "AM" => added += 1,
                " M" | "M " | "MM" => modified += 1,
                " D" | "D " | "AD" => deleted += 1,
                _ => {}
            }
        }
        Some(GitStatus { branch, added, modified, deleted })
    }
}
