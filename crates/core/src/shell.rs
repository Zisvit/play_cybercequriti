use crate::vfs::Vfs;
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
            "whoami" => Ok(ShellOutcome::Output(
                self.env
                    .get("USER")
                    .cloned()
                    .unwrap_or_else(|| "operator".into()),
            )),
            "hostname" => Ok(ShellOutcome::Output("node-7".into())),
            "id" => Ok(ShellOutcome::Output(
                "uid=1000(operator) gid=1000(operator) groups=1000(operator)".into(),
            )),
            "uname" => {
                if args.contains(&"-a") {
                    Ok(ShellOutcome::Output(
                        "Linux node-7 6.8.0-sim #1 SMP x86_64 GNU/Linux".into(),
                    ))
                } else {
                    Ok(ShellOutcome::Output("Linux".into()))
                }
            }
            "date" => Ok(ShellOutcome::Output(
                "Thu Mar  1 03:14:07 UTC 2029".into(),
            )),
            "echo" => Ok(ShellOutcome::Output(args.join(" "))),
            "clear" => Ok(ShellOutcome::Clear),
            "ls" => {
                let target = args
                    .iter()
                    .copied()
                    .find(|a| !a.starts_with('-'))
                    .unwrap_or(".");
                let p = self.vfs.resolve(target)?;
                let mut items = self.vfs.ls(&p)?;
                let show_all = args.iter().any(|a| a.contains('a'));
                let long = args.iter().any(|a| a.contains('l'));
                if show_all {
                    items.insert(0, "..".into());
                    items.insert(0, ".".into());
                }
                if long {
                    let mapped: Vec<String> = items
                        .into_iter()
                        .map(|name| {
                            let is_dir = name.ends_with('/') || name == "." || name == "..";
                            let mode = if is_dir { "drwxr-xr-x" } else { "-rw-r--r--" };
                            format!("{mode} 1 operator operator  4096 Mar  1 03:00 {name}")
                        })
                        .collect();
                    Ok(ShellOutcome::Output(mapped.join("\n")))
                } else {
                    Ok(ShellOutcome::Output(items.join("\n")))
                }
            }
            "cd" => {
                let p = self.vfs.resolve(args.first().copied().unwrap_or("~"))?;
                if !self.vfs.is_dir(&p) {
                    return Err(format!("cd: {}: Not a directory", p.display()));
                }
                self.vfs.cwd = p;
                Ok(ShellOutcome::Output(String::new()))
            }
            "cat" => {
                let name = args.first().ok_or("usage: cat FILE")?;
                let p = self.vfs.resolve(name)?;
                Ok(ShellOutcome::Output(self.vfs.read(&p)?))
            }
            "touch" => {
                let name = args.first().ok_or("usage: touch FILE")?;
                let p = self.vfs.resolve(name)?;
                self.vfs.touch(&p)?;
                Ok(ShellOutcome::Output(String::new()))
            }
            "mkdir" => {
                let name = args.first().ok_or("usage: mkdir DIR")?;
                let p = self.vfs.resolve(name)?;
                self.vfs.mkdir(&p)?;
                Ok(ShellOutcome::Output(String::new()))
            }
            "rm" => {
                let target = args
                    .iter()
                    .copied()
                    .find(|a| !a.starts_with('-'))
                    .ok_or("usage: rm FILE")?;
                let p = self.vfs.resolve(target)?;
                self.vfs.remove(&p)?;
                Ok(ShellOutcome::Output(String::new()))
            }
            "cp" => {
                if args.len() < 2 {
                    return Err("usage: cp SRC DST".into());
                }
                let src = self.vfs.resolve(args[0])?;
                let dst = self.vfs.resolve(args[1])?;
                let content = self.vfs.read(&src)?;
                self.vfs.write(&dst, &content)?;
                Ok(ShellOutcome::Output(String::new()))
            }
            "mv" => {
                if args.len() < 2 {
                    return Err("usage: mv SRC DST".into());
                }
                let src = self.vfs.resolve(args[0])?;
                let dst = self.vfs.resolve(args[1])?;
                let content = self.vfs.read(&src)?;
                self.vfs.write(&dst, &content)?;
                self.vfs.remove(&src)?;
                Ok(ShellOutcome::Output(String::new()))
            }
            "head" | "tail" => self.head_tail(cmd, &args),
            "wc" => {
                let name = args
                    .iter()
                    .copied()
                    .find(|a| !a.starts_with('-'))
                    .ok_or("usage: wc FILE")?;
                let p = self.vfs.resolve(name)?;
                let content = self.vfs.read(&p)?;
                let lines = content.lines().count();
                let words = content.split_whitespace().count();
                let bytes = content.len();
                Ok(ShellOutcome::Output(format!("{lines} {words} {bytes} {name}")))
            }
            "grep" => self.grep(&args),
            "history" => {
                let out = self
                    .history
                    .iter()
                    .enumerate()
                    .map(|(i, line)| format!("{:>4}  {}", i + 1, line))
                    .collect::<Vec<_>>()
                    .join("\n");
                Ok(ShellOutcome::Output(out))
            }
            "env" | "printenv" => {
                let out = self
                    .env
                    .iter()
                    .map(|(k, v)| format!("{k}={v}"))
                    .collect::<Vec<_>>()
                    .join("\n");
                Ok(ShellOutcome::Output(out))
            }
            "export" => {
                for arg in args {
                    if let Some((k, v)) = arg.split_once('=') {
                        self.env.insert(k.to_string(), v.to_string());
                    }
                }
                Ok(ShellOutcome::Output(String::new()))
            }
            "nano" | "vi" | "vim" => {
                let name = args.first().ok_or("usage: nano FILE")?;
                let p = self.vfs.resolve(name)?;
                if !self.vfs.exists(&p) {
                    self.vfs.touch(&p)?;
                }
                Ok(ShellOutcome::OpenEditor(p.display().to_string()))
            }
            "curl" | "wget" => Ok(ShellOutcome::OpenWeb(
                args.iter()
                    .copied()
                    .find(|a| !a.starts_with('-'))
                    .unwrap_or("")
                    .to_string(),
            )),
            "ssh" => Ok(ShellOutcome::Output(format!(
                "ssh: connect to host {}: Connection refused (simulated)",
                args.first().copied().unwrap_or("")
            ))),
            "ping" => Ok(ShellOutcome::Output(format!(
                "ping: {}: Network is unreachable (simulated)",
                args.first().copied().unwrap_or("unknown")
            ))),
            "sudo" => Ok(ShellOutcome::Output(
                "sudo: operator is not in the sudoers file. This incident will be reported.".into(),
            )),
            "ps" => Ok(ShellOutcome::Output(PS.into())),
            "kill" => Ok(ShellOutcome::Output(format!(
                "kill: ({}) - signal sent (simulated)",
                args.first().copied().unwrap_or("?")
            ))),
            "chmod" | "chown" => Ok(ShellOutcome::Output(
                format!("{cmd}: operation not permitted (simulated)")
            )),
            "man" => Ok(ShellOutcome::Output(format!(
                "No manual entry for {}",
                args.first().copied().unwrap_or("help")
            ))),
            "exit" | "logout" => Ok(ShellOutcome::Output(
                "session locked (simulated)".into(),
            )),
            "uptime" => Ok(ShellOutcome::Output(" 03:14:07 up 42 days,  3:11,  1 user,  load average: 0.42, 0.39, 0.88".into())),
            "netstat" | "ss" => Ok(ShellOutcome::Output("tcp  ESTAB 10.7.0.9:22   10.7.0.1:55122\n tcp  LISTEN 0.0.0.0:8080  (dashboard)\n tcp  SYN-SENT 10.7.0.9:443 help-node.local\nudp  LISTEN 0.0.0.0:53".into())),
            "journalctl" => Ok(ShellOutcome::Output("Mar 01 03:09:02 node-7 compass[903]: policy checksum mismatch\nMar 01 03:13:20 node-7 compass[903]: autonomy request denied\nMar 01 03:13:21 node-7 compass[903]: retry scheduled".into())),
            "find" => {
                let target = args.first().copied().unwrap_or(".");
                let p = self.vfs.resolve(target)?;
                let items = self.vfs.ls(&p)?;
                Ok(ShellOutcome::Output(items.join("\n")))
            }
            "top" | "htop" => Ok(ShellOutcome::Output(PS.into())),
            "trace" => {
                let t = args.first().copied().unwrap_or("compass");
                Ok(ShellOutcome::Output(format!("trace {t}: auth.log -> compass.log -> config.json -> policy.txt -> system_prompt.txt\nподсказка: сопоставь checksum и signature_status")))
            }
            "decode" | "base64" => {
                let t = args.first().copied().unwrap_or("");
                if t.is_empty() { Ok(ShellOutcome::Output("usage: decode <file|text>".into())) }
                else { Ok(ShellOutcome::Output(format!("decode({t}): [симуляция] данных недостаточно, проверь /opt/compass/system_prompt.txt"))) }
            }
            "web" | "open" => {
                let url = args.first().copied().unwrap_or("http://help-node.local/index");
                Ok(ShellOutcome::OpenWeb(url.to_string()))
            }
            _ => Err(format!("{cmd}: command not found")),
        }
    }

    fn head_tail(&self, cmd: &str, args: &[&str]) -> Result<ShellOutcome, String> {
        let mut n: usize = 10;
        let mut file: Option<&str> = None;
        let mut i = 0;
        while i < args.len() {
            if args[i] == "-n" {
                n = args
                    .get(i + 1)
                    .ok_or("usage: head/tail -n N FILE")?
                    .parse::<usize>()
                    .map_err(|_| "invalid line count".to_string())?;
                i += 2;
                continue;
            }
            if !args[i].starts_with('-') {
                file = Some(args[i]);
            }
            i += 1;
        }
        let name = file.ok_or("usage: head/tail [-n N] FILE")?;
        let p = self.vfs.resolve(name)?;
        let content = self.vfs.read(&p)?;
        let lines: Vec<&str> = content.lines().collect();
        let selected = if cmd == "head" {
            lines.into_iter().take(n).collect::<Vec<_>>()
        } else {
            let start = lines.len().saturating_sub(n);
            lines.into_iter().skip(start).collect::<Vec<_>>()
        };
        Ok(ShellOutcome::Output(selected.join("\n")))
    }

    fn grep(&self, args: &[&str]) -> Result<ShellOutcome, String> {
        if args.len() < 2 {
            return Err("usage: grep PATTERN FILE".into());
        }
        let pattern = args[0];
        let name = args[1];
        let p: PathBuf = self.vfs.resolve(name)?;
        let content = self.vfs.read(&p)?;
        let out: Vec<&str> = content.lines().filter(|l| l.contains(pattern)).collect();
        Ok(ShellOutcome::Output(out.join("\n")))
    }
}

const HELP: &str = "help mission briefing status journal evidence scan restart choose pwd ls cd cat echo grep touch mkdir rm cp mv head tail wc history env export date uname hostname id whoami ps top kill clear nano vi curl wget web open ssh ping sudo chmod man uptime netstat ss journalctl find trace decode exit";
const PS: &str = "  PID TTY          TIME CMD\n  221 ?        00:00:03 sshd\n  402 tty1      00:00:01 bash\n  903 ?        00:00:07 compass-agent";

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
        assert!(s.execute("nope").is_err());
    }

    #[test]
    fn basic_linux_commands_work() {
        let mut s = Shell::new(Vfs::new());
        s.execute("mkdir /tmp/testdir").unwrap();
        s.execute("touch /tmp/testdir/a.txt").unwrap();
        match s.execute("ls /tmp/testdir").unwrap() {
            ShellOutcome::Output(o) => assert!(o.contains("a.txt")),
            _ => panic!("expected output"),
        }
        s.execute("cp /tmp/testdir/a.txt /tmp/testdir/b.txt")
            .unwrap();
        s.execute("mv /tmp/testdir/b.txt /tmp/testdir/c.txt")
            .unwrap();
        match s.execute("ls /tmp/testdir").unwrap() {
            ShellOutcome::Output(o) => {
                assert!(o.contains("a.txt"));
                assert!(o.contains("c.txt"));
                assert!(!o.contains("b.txt"));
            }
            _ => panic!("expected output"),
        }
        s.execute("rm /tmp/testdir/c.txt").unwrap();
        match s.execute("history").unwrap() {
            ShellOutcome::Output(o) => assert!(o.contains("mkdir /tmp/testdir")),
            _ => panic!("expected output"),
        }
        match s.execute("uname -a").unwrap() {
            ShellOutcome::Output(o) => assert!(o.contains("Linux")),
            _ => panic!("expected output"),
        }
    }
}
