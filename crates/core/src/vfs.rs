use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub struct VFile {
    pub content: String,
    pub mode: u16,
    pub owner: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum VNode {
    File(VFile),
    Dir,
}

#[derive(Debug)]
pub struct Vfs {
    nodes: BTreeMap<PathBuf, VNode>,
    pub cwd: PathBuf,
}

impl Default for Vfs {
    fn default() -> Self {
        Self::new()
    }
}

impl Vfs {
    pub fn new() -> Self {
        let mut nodes = BTreeMap::new();
        nodes.insert(PathBuf::from("/"), VNode::Dir);
        for d in ["/home", "/home/operator", "/var", "/var/log", "/etc", "/srv"] {
            nodes.insert(PathBuf::from(d), VNode::Dir);
        }
        nodes.insert(
            PathBuf::from("/var/log/auth.log"),
            VNode::File(VFile {
                content: "Mar  1 03:00:01 node sshd[221]: Accepted publickey for operator\n".into(),
                mode: 0o640,
                owner: "root".into(),
            }),
        );
        nodes.insert(
            PathBuf::from("/etc/hostname"),
            VNode::File(VFile {
                content: "node-7\n".into(),
                mode: 0o644,
                owner: "root".into(),
            }),
        );
        Self {
            nodes,
            cwd: PathBuf::from("/home/operator"),
        }
    }

    pub fn resolve(&self, raw: &str) -> Result<PathBuf, String> {
        let raw = if raw == "~" {
            "/home/operator".to_string()
        } else if let Some(rest) = raw.strip_prefix("~/") {
            format!("/home/operator/{rest}")
        } else {
            raw.to_string()
        };
        let p = if raw.starts_with('/') {
            PathBuf::from(&raw)
        } else {
            self.cwd.join(&raw)
        };
        let mut out = PathBuf::new();
        for c in p.components() {
            match c {
                Component::RootDir => out.push("/"),
                Component::CurDir => {}
                Component::ParentDir => {
                    out.pop();
                }
                Component::Normal(s) => out.push(s),
                _ => return Err("unsupported path".into()),
            }
        }
        Ok(out)
    }

    pub fn get(&self, path: &Path) -> Option<&VNode> {
        self.nodes.get(path)
    }

    pub fn read(&self, path: &Path) -> Result<String, String> {
        match self.nodes.get(path) {
            Some(VNode::File(f)) => Ok(f.content.clone()),
            Some(VNode::Dir) => Err(format!("{}: Is a directory", path.display())),
            None => Err(format!("{}: No such file or directory", path.display())),
        }
    }

    pub fn write(&mut self, path: &Path, content: &str) -> Result<(), String> {
        let parent = path.parent().ok_or("invalid path")?;
        if !matches!(self.nodes.get(parent), Some(VNode::Dir)) {
            return Err(format!("{}: No such directory", parent.display()));
        }
        let owner = self
            .nodes
            .get(path)
            .and_then(|n| match n {
                VNode::File(f) => Some(f.owner.clone()),
                _ => None,
            })
            .unwrap_or_else(|| "operator".into());
        self.nodes.insert(
            path.to_path_buf(),
            VNode::File(VFile {
                content: content.to_string(),
                mode: 0o644,
                owner,
            }),
        );
        Ok(())
    }

    pub fn ls(&self, path: &Path) -> Result<Vec<String>, String> {
        if !matches!(self.nodes.get(path), Some(VNode::Dir)) {
            return Err(format!("{}: Not a directory", path.display()));
        }
        let raw = path.to_string_lossy();
        let prefix = if raw == "/" {
            "/".to_string()
        } else {
            format!("{raw}/")
        };
        let mut out = Vec::new();
        for (p, n) in &self.nodes {
            let s = p.to_string_lossy();
            if let Some(rest) = s.strip_prefix(&prefix) {
                if !rest.contains('/') && !rest.is_empty() {
                    out.push(match n {
                        VNode::Dir => format!("{rest}/"),
                        VNode::File(_) => rest.to_string(),
                    });
                }
            }
        }
        out.sort();
        Ok(out)
    }

    pub fn remove(&mut self, path: &Path) -> Result<(), String> {
        if self.nodes.remove(path).is_some() {
            Ok(())
        } else {
            Err(format!("{}: No such file", path.display()))
        }
    }

    pub fn snapshot(&self) -> BTreeMap<PathBuf, VNode> {
        self.nodes.clone()
    }

    pub fn restore(&mut self, snap: BTreeMap<PathBuf, VNode>) {
        self.nodes = snap;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeded_files_are_readable() {
        let v = Vfs::new();
        assert!(v.read(Path::new("/var/log/auth.log")).unwrap().contains("sshd"));
    }

    #[test]
    fn resolve_handles_dotdot_and_tilde() {
        let v = Vfs::new();
        assert_eq!(v.resolve("../etc").unwrap(), PathBuf::from("/home/etc"));
        assert_eq!(v.resolve("~/notes.txt").unwrap(), PathBuf::from("/home/operator/notes.txt"));
    }

    #[test]
    fn write_then_read_and_snapshot_restore() {
        let mut v = Vfs::new();
        v.write(Path::new("/home/operator/note"), "hello").unwrap();
        assert_eq!(v.read(Path::new("/home/operator/note")).unwrap(), "hello");
        let snap = v.snapshot();
        v.remove(Path::new("/home/operator/note")).unwrap();
        assert!(v.read(Path::new("/home/operator/note")).is_err());
        v.restore(snap);
        assert_eq!(v.read(Path::new("/home/operator/note")).unwrap(), "hello");
    }

    #[test]
    fn ls_lists_only_direct_children() {
        let v = Vfs::new();
        let items = v.ls(Path::new("/var/log")).unwrap();
        assert!(items.contains(&"auth.log".to_string()));
    }
}
