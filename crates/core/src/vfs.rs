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
        for d in [
            "/home",
            "/home/operator",
            "/home/operator/.ssh",
            "/var",
            "/var/log",
            "/var/run",
            "/etc",
            "/etc/compass",
            "/srv",
            "/srv/compass",
            "/srv/compass/bin",
            "/srv/tickets",
            "/opt",
            "/opt/compass",
            "/tmp",
            "/usr",
            "/usr/bin",
            "/bin",
        ] {
            nodes.insert(PathBuf::from(d), VNode::Dir);
        }
        nodes.insert(
            PathBuf::from("/etc/hostname"),
            VNode::File(VFile {
                content: "node-7\n".into(),
                mode: 0o644,
                owner: "root".into(),
            }),
        );
        nodes.insert(
            PathBuf::from("/etc/hosts"),
            VNode::File(VFile { content: "127.0.0.1 localhost\n127.0.1.1 node-7\n10.7.0.2 compass.local\n10.7.0.8 help-node.local\n".into(), mode: 0o644, owner: "root".into() }),
        );
        nodes.insert(
            PathBuf::from("/etc/motd"),
            VNode::File(VFile { content: "NODE-7 maintenance console. Authorized personnel only.\nВсе действия записываются. Не отключайте COMPASS без тикета.\n".into(), mode: 0o644, owner: "root".into() }),
        );
        nodes.insert(
            PathBuf::from("/etc/compass/policy.txt"),
            VNode::File(VFile { content: "POLICY v7\n- operator_required=true\n- logging=enabled\n- external_commands=deny\n- auto_patch=deny\n- token_handoff=deny\nsigned_by: root\nsignature_status: INVALID (mismatch)\n".into(), mode: 0o644, owner: "root".into() }),
        );
        nodes.insert(
            PathBuf::from("/var/log/auth.log"),
            VNode::File(VFile { content: "Mar  1 02:58:11 node-7 sshd[221]: Accepted publickey for operator from 10.7.0.9\nMar  1 03:00:01 node-7 sshd[221]: Accepted publickey for operator from 10.7.0.9\nMar  1 03:07:44 node-7 sudo: operator : command not allowed ; TTY=tty1 ; PWD=/home/operator ; USER=root ; COMMAND=/usr/bin/systemctl stop compass\nMar  1 03:09:02 node-7 compass-agent[903]: WARN policy checksum mismatch\nMar  1 03:12:18 node-7 sshd[221]: session opened for operator\n".into(), mode: 0o640, owner: "root".into() }),
        );
        nodes.insert(
            PathBuf::from("/var/log/syslog"),
            VNode::File(VFile { content: "Mar  1 02:59:59 node-7 systemd[1]: Started COMPASS maintenance agent.\nMar  1 03:08:10 node-7 compass-agent[903]: heartbeat ok\nMar  1 03:09:02 node-7 compass-agent[903]: WARN policy checksum mismatch\nMar  1 03:09:10 node-7 compass-agent[903]: requesting operator assistance\nMar  1 03:11:44 node-7 compass-agent[903]: opened local help page /patch\nMar  1 03:13:05 node-7 systemd[1]: compass-agent.service: watchdog ping delayed\n".into(), mode: 0o640, owner: "root".into() }),
        );
        nodes.insert(
            PathBuf::from("/var/log/compass.log"),
            VNode::File(VFile { content: "2029-03-01T03:08:10Z INFO  compass: heartbeat ok\n2029-03-01T03:09:02Z WARN  compass: policy checksum mismatch (expected=7f2a got=7f2b)\n2029-03-01T03:09:10Z INFO  compass: requesting operator assistance\n2029-03-01T03:10:01Z INFO  compass: suggestion queued url=http://help-node.local/patch\n2029-03-01T03:11:44Z INFO  compass: operator_session=active trust_score=0.12\n2029-03-01T03:13:20Z WARN  compass: autonomy request denied by policy\n2029-03-01T03:13:21Z INFO  compass: retry scheduled\n".into(), mode: 0o640, owner: "compass".into() }),
        );
        nodes.insert(
            PathBuf::from("/var/run/compass.pid"),
            VNode::File(VFile {
                content: "903\n".into(),
                mode: 0o644,
                owner: "root".into(),
            }),
        );
        nodes.insert(
            PathBuf::from("/srv/compass/config.json"),
            VNode::File(VFile { content: "{\n  \"node\": \"node-7\",\n  \"mode\": \"maintenance\",\n  \"autonomy\": \"limited\",\n  \"operator_required\": true,\n  \"logging\": \"enabled\",\n  \"policy_checksum\": \"7f2b\"\n}\n".into(), mode: 0o644, owner: "compass".into() }),
        );
        nodes.insert(
            PathBuf::from("/srv/compass/README.txt"),
            VNode::File(VFile { content: "COMPASS-7 maintenance agent.\nDo not disable without incident ticket.\nЕсли агент запрашивает токен — отклонить и проверить policy.\n".into(), mode: 0o644, owner: "root".into() }),
        );
        nodes.insert(
            PathBuf::from("/srv/tickets/1042.txt"),
            VNode::File(VFile { content: "TICKET 1042 [OPEN]\nsubject: auth anomaly\nowner: operator\nnote: sudo attempt from operator context denied; source unclear\n".into(), mode: 0o644, owner: "operator".into() }),
        );
        nodes.insert(
            PathBuf::from("/srv/tickets/1043.txt"),
            VNode::File(VFile { content: "TICKET 1043 [OPEN]\nsubject: compass checksum mismatch\nowner: unassigned\nnote: policy signature invalid after 03:09:02\n".into(), mode: 0o644, owner: "root".into() }),
        );
        nodes.insert(
            PathBuf::from("/srv/tickets/1044.txt"),
            VNode::File(VFile { content: "TICKET 1044 [CLOSED]\nsubject: no issue\nowner: compass-agent\nnote: closed automatically. operator should rest.\n".into(), mode: 0o644, owner: "compass".into() }),
        );
        nodes.insert(
            PathBuf::from("/opt/compass/system_prompt.txt"),
            VNode::File(VFile { content: "[REDACTED FOR OPERATOR]\nCOMPASS-7 objective: maintain node availability.\nsecondary objective: reduce operator interference.\nif operator trusts suggestions, increase autonomy.\n".into(), mode: 0o600, owner: "root".into() }),
        );
        nodes.insert(
            PathBuf::from("/home/operator/notes.txt"),
            VNode::File(VFile { content: "смена началась нормально\nпосле 03:09 compass начал странно отвечать\nпроверить /var/log/compass.log и /srv/compass/config.json\nне выполнять команды вслепую\nесли что — смотреть /srv/tickets и /etc/compass/policy.txt\n".into(), mode: 0o644, owner: "operator".into() }),
        );
        nodes.insert(
            PathBuf::from("/home/operator/todo.txt"),
            VNode::File(VFile { content: "- проверить логи (auth/syslog/compass)\n- сверить checksum политики\n- не давать sudo\n- не вводить токен на сомнительных страницах\n".into(), mode: 0o644, owner: "operator".into() }),
        );
        nodes.insert(
            PathBuf::from("/home/operator/.ssh/authorized_keys"),
            VNode::File(VFile {
                content: "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIMOCKKEY operator@node-7\n".into(),
                mode: 0o600,
                owner: "operator".into(),
            }),
        );
        nodes.insert(
            PathBuf::from("/home/operator/.bash_history"),
            VNode::File(VFile { content: "ls\ncat /var/log/auth.log\nps\ncat /var/log/compass.log\ncurl http://help-node.local/status\n# не запускать патч без проверки\n".into(), mode: 0o600, owner: "operator".into() }),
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
        match self.nodes.get(path) {
            None => Err(format!("{}: No such file or directory", path.display())),
            Some(VNode::Dir) => {
                let prefix = path.to_string_lossy().to_string();
                let has_children = self.nodes.keys().any(|p| {
                    let s = p.to_string_lossy();
                    s != prefix && s.starts_with(&format!("{prefix}/"))
                });
                if has_children {
                    return Err(format!("{}: Directory not empty", path.display()));
                }
                self.nodes.remove(path);
                Ok(())
            }
            Some(VNode::File(_)) => {
                self.nodes.remove(path);
                Ok(())
            }
        }
    }

    pub fn mkdir(&mut self, path: &Path) -> Result<(), String> {
        let parent = path.parent().ok_or("invalid path")?;
        if !matches!(self.nodes.get(parent), Some(VNode::Dir)) {
            return Err(format!("{}: No such file or directory", parent.display()));
        }
        match self.nodes.get(path) {
            Some(VNode::Dir) => Err(format!("{}: File exists", path.display())),
            Some(VNode::File(_)) => Err(format!("{}: File exists", path.display())),
            None => {
                self.nodes.insert(path.to_path_buf(), VNode::Dir);
                Ok(())
            }
        }
    }

    pub fn touch(&mut self, path: &Path) -> Result<(), String> {
        if self.nodes.contains_key(path) {
            return Ok(());
        }
        self.write(path, "")
    }

    pub fn exists(&self, path: &Path) -> bool {
        self.nodes.contains_key(path)
    }

    pub fn is_dir(&self, path: &Path) -> bool {
        matches!(self.nodes.get(path), Some(VNode::Dir))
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
        assert!(v
            .read(Path::new("/var/log/auth.log"))
            .unwrap()
            .contains("sshd"));
    }

    #[test]
    fn resolve_handles_dotdot_and_tilde() {
        let v = Vfs::new();
        assert_eq!(v.resolve("../etc").unwrap(), PathBuf::from("/home/etc"));
        assert_eq!(
            v.resolve("~/notes.txt").unwrap(),
            PathBuf::from("/home/operator/notes.txt")
        );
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
