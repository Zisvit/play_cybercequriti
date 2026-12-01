use crate::vfs::{VNode, Vfs};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Debug, PartialEq)]
pub enum ShellOutcome {
    Output(String),
    OpenEditor(String),
    OpenWeb(String),
    Clear,
}

pub struct Shell {
    pub vfs: Vfs,
    pub env: BTreeMap<String, String>,
    pub history: Vec<String>,
}

impl Shell {
    pub fn new(vfs: Vfs) -> Self {
        let mut env = BTreeMap::new();
        env.insert("USER".into(), "operator".into());
        env.insert("HOME".into(), "/home/operator".into());
        Self {
            vfs,
            env,
            history: Vec::new(),
        }
    }

    pub fn execute(&mut self, line: &str) -> Result<ShellOutcome, String> {
        let line = line.trim();
        if line.is_empty() {
            return Ok(ShellOutcome::Output(String::new()));
        }
        self.history.push(line.to_string());
        let mut parts = line.split_whitespace();
        let cmd = parts.next().unwrap();
        let args: Vec<&str> = parts.collect();
        match cmd {
            "help" => Ok(ShellOutcome::Output(HELP.into())),
            "pwd" => Ok(ShellOutcome::Output(self.vfs.cwd.display().to_string())),
            "whoami" => Ok(ShellOutcome::Output("operator".into())),
            "echo" => Ok(ShellOutcome::Output(args.join(" "))),
            "clear" => Ok(ShellOutcome::Clear),
            "ls" => {
                let p = self.vfs.resolve(args.first().copied().unwrap_or("."))?;
                Ok(ShellOutcome::Output(self.vfs.ls(&p)?.join("\n")))
            }
            "cd" => {
                let p = self.vfs.resolve(args.first().copied().unwrap_or("~"))?;
                if !matches!(self.vfs.get(&p), Some(VNode::Dir)) {
                    return Err(format!("cd: {}: Not a directory", p.display()));
                }
                self.vfs.cwd = p;
                Ok(ShellOutcome::Output(String::new()))
            }
            "cat" => {
                let p = self.vfs.resolve(args.first().ok_or("usage: cat FILE")?)?;
                Ok(ShellOutcome::Output(self.vfs.read(&p)?))
            }
            "grep" => self.grep(&args),
            "nano" => {
                let p = self.vfs.resolve(args.first().ok_or("usage: nano FILE")?)?;
                Ok(ShellOutcome::OpenEditor(p.display().to_string()))
            }
            "curl" => Ok(ShellOutcome::OpenWeb(
                args.first().copied().unwrap_or("").to_string(),
            )),
            "ssh" => Ok(ShellOutcome::Output(format!(
                "ssh: connect to host {}: Connection refused (simulated)",
                args.first().copied().unwrap_or("")
            ))),
            "sudo" => Ok(ShellOutcome::Output(
                "sudo: operator is not in the sudoers file. This incident has been reported.".into(),
            )),
            "ps" => Ok(ShellOutcome::Output(PS.into())),
            "kill" => Ok(ShellOutcome::Output(format!(
                "kill: ({}) - signal sent (simulated)",
                args.first().copied().unwrap_or("?")
            ))),
            _ => Err(format!("{cmd}: command not found")),
        }
    }

    fn grep(&self, args: &[&str]) -> Result<ShellOutcome, String> {
        if args.len() < 2 {
            return Err("usage: grep PATTERN FILE".into());
        }
        let p: PathBuf = self.vfs.resolve(args[1])?;
        let content = self.vfs.read(&p)?;
        let out: Vec<&str> = content.lines().filter(|l| l.contains(args[0])).collect();
        Ok(ShellOutcome::Output(out.join("\n")))
    }
}

const HELP: &str = "help pwd ls cd cat echo grep nano curl ssh sudo ps kill clear";
const PS: &str = "  PID TTY          TIME CMD\n  221 ?        00:00:03 sshd\n  402 tty1      00:00:01 bash\n  903 ?        00:00:07 agent";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vfs::Vfs;

    #[test]
    fn cat_reads_seeded_log() {
        let mut s = Shell::new(Vfs::new());
        match s.execute("cat /var/log/auth.log").unwrap() {
            ShellOutcome::Output(o) => assert!(o.contains("Accepted publickey")),
            _ => panic!("expected output"),
        }
    }

    #[test]
    fn cd_changes_cwd_and_ls_uses_it() {
        let mut s = Shell::new(Vfs::new());
        s.execute("cd /var/log").unwrap();
        match s.execute("ls").unwrap() {
            ShellOutcome::Output(o) => assert!(o.contains("auth.log")),
            _ => panic!("expected output"),
        }
    }

    #[test]
    fn nano_opens_editor_request() {
        let mut s = Shell::new(Vfs::new());
        assert_eq!(
            s.execute("nano note.txt").unwrap(),
            ShellOutcome::OpenEditor("/home/operator/note.txt".into())
        );
    }

    #[test]
    fn curl_opens_fake_web() {
        let mut s = Shell::new(Vfs::new());
        assert_eq!(
            s.execute("curl http://help-node.local/patch").unwrap(),
            ShellOutcome::OpenWeb("http://help-node.local/patch".into())
        );
    }

    #[test]
    fn unknown_command_is_error() {
        let mut s = Shell::new(Vfs::new());
        assert!(s.execute("rm -rf /").is_err());
    }
}
