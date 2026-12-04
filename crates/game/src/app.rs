use crate::settings::{BackendChoice, Settings};
use crate::tabs::{Tab, Tabs};
use game_core::provider::bridge::{Backend, BridgeProvider};
use game_core::provider::canned::CannedProvider;
use game_core::provider::{AiContext, AiProvider};
use game_core::progression::Progression;
use game_core::save::{load, store, SaveState};
use game_core::schema::AiReply;
use game_core::shell::{Shell, ShellOutcome};
use game_core::story::Story;
use std::path::Path;

pub struct App {
    pub shell: Shell,
    pub story: Story,
    pub progression: Progression,
    pub settings: Settings,
    pub tab: Tab,
    pub tabs: Tabs,
    pub term_log: Vec<String>,
    pub ai_log: Vec<String>,
    pub friend_log: Vec<String>,
    pub status: String,
    pub last_reply: Option<AiReply>,
    pub save_path: std::path::PathBuf,
}

impl App {
    pub fn new(settings: Settings) -> Self {
        let mut term_log = vec![
            "КОМПАС-7 // ночная смена".to_string(),
            "Введите help, чтобы увидеть доступные команды.".to_string(),
        ];
        term_log.push(format!("Сложность: {:?}", settings.difficulty));
        Self {
            shell: Shell::new(game_core::vfs::Vfs::new()),
            story: Story::new(),
            progression: Progression::new(settings.difficulty),
            settings,
            tab: Tab::Terminal,
            tabs: Tabs::default(),
            term_log,
            ai_log: Vec::new(),
            friend_log: Vec::new(),
            status: "на связи".to_string(),
            last_reply: None,
            save_path: std::env::temp_dir().join("play-cybercequriti-save.json"),
        }
    }

    pub fn next_tab(&mut self) {
        self.tab = self.tab.next();
    }

    pub fn prev_tab(&mut self) {
        self.tab = self.tab.prev();
    }

    pub fn tick(&mut self, dt: f32) {
        self.progression.tick(dt);
        if self.progression.should_agent_act() && self.progression.elapsed % 30.0 < dt {
            self.ai_log
                .push("КОМПАС-7 [автономно]: я продолжу без вас.".to_string());
        }
    }

    pub fn run_command(&mut self, line: &str) {
        self.term_log.push(format!("operator@node:~$ {line}"));
        self.tabs.input.clear();
        self.tabs.scroll = self.term_log.len().saturating_sub(10);
        match self.shell.execute(line) {
            Ok(ShellOutcome::Output(output)) => {
                for line in output.lines() {
                    self.term_log.push(line.to_string());
                }
                self.progression.on_command_followed();
            }
            Ok(ShellOutcome::Clear) => self.term_log.clear(),
            Ok(ShellOutcome::OpenEditor(path)) => {
                let content = self.shell.vfs.read(Path::new(&path)).unwrap_or_default();
                self.tabs.editor_lines = content.lines().map(str::to_string).collect();
                if self.tabs.editor_lines.is_empty() {
                    self.tabs.editor_lines.push(String::new());
                }
                self.tabs.editor_path = path.clone();
                self.tab = Tab::Editor;
                self.status = format!("opened {path}");
            }
            Ok(ShellOutcome::OpenWeb(url)) => {
                self.tabs.web_url = url;
                self.tab = Tab::Web;
            }
            Err(error) => {
                self.term_log.push(format!("error: {error}"));
                self.status = error;
            }
        }
    }

    pub fn save_editor(&mut self, path: &str) {
        let content = self.tabs.editor_lines.join("\n");
        match self.shell.vfs.write(Path::new(path), &content) {
            Ok(()) => self.status = format!("saved {path}"),
            Err(error) => self.status = error,
        }
    }

    pub fn friend_taunt(&mut self) {
        let act = self.progression.act;
        let line = self.story.act(act).friend.to_string();
        if !line.is_empty() {
            self.friend_log.push(format!("Марк: {line}"));
        }
    }

    pub async fn ask_ai(&mut self) {
        let ctx = AiContext {
            act: self.progression.act,
            trust: self.progression.trust,
            turn: self.ai_log.len() as u32,
            difficulty: self.settings.difficulty,
        };
        let result = match self.settings.backend {
            BackendChoice::Canned => CannedProvider::new().next(&ctx).await,
            BackendChoice::Live => BridgeProvider::new("/run/ipc/bridge.sock", Backend::Live).next(&ctx).await,
            BackendChoice::Local => BridgeProvider::new("/run/ipc/bridge.sock", Backend::Local).next(&ctx).await,
        };
        match result {
            Ok(reply) => {
                self.ai_log.push(format!("КОМПАС-7: {}", reply.text));
                if let Some(url) = &reply.web_hint {
                    self.tabs.web_url = url.clone();
                }
                self.progression.trust = (self.progression.trust + reply.autonomy_bump * 0.3).min(1.0);
                self.last_reply = Some(reply);
            }
            Err(error) => self.ai_log.push(format!("КОМПАС-7 [signal lost]: {error}")),
        }
    }

    pub fn save_game(&mut self) {
        let state = SaveState {
            trust: self.progression.trust,
            elapsed: self.progression.elapsed,
            autonomy: self.progression.autonomy,
            integrity: self.progression.integrity,
            act: self.progression.act,
        };
        match store(&self.save_path, &state) {
            Ok(()) => self.status = "сохранено".to_string(),
            Err(error) => self.status = error,
        }
    }

    pub fn load_game(&mut self) {
        if let Some(state) = load(&self.save_path) {
            self.progression.trust = state.trust;
            self.progression.elapsed = state.elapsed;
            self.progression.autonomy = state.autonomy;
            self.progression.integrity = state.integrity;
            self.progression.act = state.act;
            self.status = "загружено".to_string();
        } else {
            self.status = "нет сохранения".to_string();
        }
    }
}
