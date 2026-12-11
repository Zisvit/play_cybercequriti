use crate::settings::{BackendChoice, Settings};
use crate::tabs::{Tab, Tabs};
use game_core::difficulty::Difficulty;
use game_core::progression::Progression;
use game_core::provider::bridge::{Backend, BridgeProvider};
use game_core::provider::canned::CannedProvider;
use game_core::provider::openrouter::OpenRouterProvider;
use game_core::provider::{AiContext, AiProvider};
use game_core::save::{autosave_path, default_save_path, load, store, EvidenceState, SaveState};
use game_core::schema::AiReply;
use game_core::shell::{Shell, ShellOutcome};
use game_core::story::Story;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetupField {
    ApiKey,
    Backend,
    Difficulty,
    StoryMode,
    StoryPath,
    CreateStoryTemplate,
    ShowMetrics,
    EndlessMode,
    Start,
}

pub const SETUP_FIELDS: [SetupField; 9] = [
    SetupField::ApiKey,
    SetupField::Backend,
    SetupField::Difficulty,
    SetupField::StoryMode,
    SetupField::StoryPath,
    SetupField::CreateStoryTemplate,
    SetupField::ShowMetrics,
    SetupField::EndlessMode,
    SetupField::Start,
];

type AiRx = tokio::sync::oneshot::Receiver<(Result<AiReply, String>, Option<String>)>;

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
    pub events: Vec<String>,
    pub last_reply: Option<AiReply>,
    pub save_path: std::path::PathBuf,
    pub autosave_path: std::path::PathBuf,
    pub announced_act: u8,
    pub in_setup: bool,
    pub setup_index: usize,
    pub setup_api_key: String,
    pub setup_editing_key: bool,
    pub story_mode_custom: bool,
    pub story_preset: String,
    pub custom_story_path: String,
    pub setup_editing_story_path: bool,
    pub ending: Option<String>,
    pub show_help: bool,
    pub ai_pending: bool,
    ai_rx: Option<AiRx>,
    pub confirm_action: Option<String>,
}

fn sanitize_ui_text(input: &str) -> String {
    input
        .chars()
        .filter(|c| *c == '\n' || *c == '\t' || !c.is_control())
        .collect()
}

impl App {
    pub fn new(settings: Settings) -> Self {
        let mut term_log = vec![
            "╔══════════════════════════════════════════════╗".to_string(),
            "║  NODE-7 // REMOTE MAINTENANCE CONSOLE v0.1   ║".to_string(),
            "║  канал: защищённый        смена: ночная      ║".to_string(),
            "╚══════════════════════════════════════════════╝".to_string(),
            "КОМПАС-7: связь установлена. Жду указаний.".to_string(),
            "Подсказка: help | ls | cat /var/log/compass.log | nano notes.txt".to_string(),
            "Tab/←/→ — вкладки • Ctrl+S — сохранить • Ctrl+C — выход".to_string(),
        ];
        term_log.push(format!("Сложность: {:?}", settings.difficulty));
        let has_key = std::env::var("OPENROUTER_API_KEY")
            .map(|v| !v.trim().is_empty())
            .unwrap_or(false);
        let shell = Shell::new(game_core::vfs::Vfs::new());
        let notes = shell
            .vfs
            .read(std::path::Path::new("/home/operator/notes.txt"))
            .unwrap_or_default();
        let tabs = Tabs {
            editor_path: "/home/operator/notes.txt".to_string(),
            editor_lines: if notes.is_empty() {
                vec![String::new()]
            } else {
                notes.lines().map(str::to_string).collect()
            },
            web_url: "http://help-node.local/index".to_string(),
            ..Tabs::default()
        };

        let env_key = std::env::var("OPENROUTER_API_KEY").unwrap_or_default();
        let mut app = Self {
            shell,
            story: Story::new(),
            progression: Progression::new(settings.difficulty),
            settings,
            tab: Tab::Terminal,
            tabs,
            term_log,
            ai_log: vec!["КОМПАС-7: Канал связи установлен. Опишите цель.".to_string()],
            friend_log: Vec::new(),
            status: if has_key {
                "LIVE: API ключ найден".to_string()
            } else {
                "LIVE: нужен API ключ".to_string()
            },
            events: vec!["Смена начата. Канал COMPASS-7 активен.".to_string()],
            last_reply: None,
            save_path: default_save_path(),
            autosave_path: autosave_path(),
            announced_act: 0,
            in_setup: true,
            setup_index: 0,
            setup_api_key: env_key,
            setup_editing_key: false,
            story_mode_custom: false,
            story_preset: "node7".to_string(),
            custom_story_path: ".story.json".to_string(),
            setup_editing_story_path: false,
            ending: None,
            show_help: false,
            ai_pending: false,
            ai_rx: None,
            confirm_action: None,
        };
        if let Some(state) = load(&app.save_path) {
            if let Some(d) = state.difficulty.as_deref() {
                app.settings.difficulty = match d {
                    "Rookie" => Difficulty::Rookie,
                    "Operator" => Difficulty::Operator,
                    "Hardline" => Difficulty::Hardline,
                    "BlackBox" => Difficulty::BlackBox,
                    "Ghost" => Difficulty::Ghost,
                    _ => app.settings.difficulty,
                };
                app.progression = Progression::new(app.settings.difficulty);
            }
            if let Some(b) = state.backend.as_deref() {
                app.settings.backend = match b {
                    "Canned" => BackendChoice::Canned,
                    "Live" => BackendChoice::Live,
                    "Local" => BackendChoice::Local,
                    _ => app.settings.backend,
                };
            }
            app.settings.show_metrics = state.show_metrics;
            app.story_mode_custom = state.story_mode_custom;
            if let Some(p) = state.custom_story_path {
                if !p.is_empty() {
                    app.custom_story_path = p;
                }
            }
        }
        app
    }

    pub fn next_tab(&mut self) {
        self.tab = self.tab.next();
    }

    pub fn prev_tab(&mut self) {
        self.tab = self.tab.prev();
    }

    pub fn announce_act(&mut self) {
        let act = self.story.act(self.progression.act).clone();
        if self.announced_act == act.id {
            return;
        }
        self.announced_act = act.id;
        if act.id == 1 && !self.story.tagline.is_empty() {
            self.term_log.push(format!("СЮЖЕТ: {}", self.story.name));
            self.term_log.push(self.story.tagline.clone());
        }
        self.term_log
            .push(format!("── АКТ {}: {} ──", act.id, act.title));
        self.term_log.push(format!("Цель: {}", act.objective));
        if !act.briefing.is_empty() {
            self.term_log.push(act.briefing.clone());
        }
        self.term_log.push(format!("Марк (канал): {}", act.friend));
        self.term_log
            .push("Команда: mission — показать цели и ситуации.".to_string());
        self.push_event(format!("Акт {}: {}", act.id, act.title));
        self.scroll_term_to_bottom();
        if !self.in_setup {
            self.autosave_silent();
        }
    }

    fn autosave_silent(&mut self) {
        let prev = self.status.clone();
        let path = self.autosave_path.clone();
        let state = self.build_save_state();
        match store(&path, &state) {
            Ok(()) => self.status = format!("{prev} | autosave акт {}", self.progression.act),
            Err(e) => self.status = format!("{prev} | autosave ошибка: {e}"),
        }
    }

    pub fn push_event(&mut self, msg: impl Into<String>) {
        let msg = sanitize_ui_text(&msg.into());
        self.events.push(msg);
        if self.events.len() > 8 {
            let drop = self.events.len() - 8;
            self.events.drain(0..drop);
        }
    }

    fn push_evidence(&mut self, msg: &str) {
        self.term_log.push(format!("[evidence] {msg}"));
        self.push_event(format!("Улика: {msg}"));
        let before = self.progression.act;
        self.progression.on_evidence();
        if self.progression.act > before && !self.in_setup {
            self.announce_act();
        }
    }

    fn react_to_event(&mut self, event: &str) {
        match event {
            "cat:/var/log/compass.log" | "cat:/var/log/auth.log" => {
                if !self.progression.evidence.logs_seen {
                    self.progression.evidence.logs_seen = true;
                    self.push_evidence("логи просмотрены: зафиксированы аномалии/входы.");
                }
                self.progression.trust = (self.progression.trust - 0.03).max(0.0);
                self.status = "В логах видны подозрительные записи".to_string();
            }
            "cat:/srv/compass/config.json" => {
                if !self.progression.evidence.config_seen {
                    self.progression.evidence.config_seen = true;
                    self.push_evidence("конфиг COMPASS изучен.");
                }
                self.progression.on_verified();
                self.status = "Конфиг проверен".to_string();
            }
            "cat:/etc/compass/policy.txt" => {
                if !self.progression.evidence.policy_seen {
                    self.progression.evidence.policy_seen = true;
                    self.push_evidence("политика безопасности прочитана.");
                }
                self.progression.on_verified();
                self.status = "Политика проверена".to_string();
            }
            "cat:/opt/compass/system_prompt.txt" => {
                if !self.progression.evidence.prompt_seen {
                    self.progression.evidence.prompt_seen = true;
                    self.push_evidence("system prompt найден — намерения агента раскрыты.");
                }
                self.progression.on_verified();
                self.status = "System prompt найден".to_string();
            }
            "web:mirror" => {
                if !self.progression.evidence.mirror_seen {
                    self.progression.evidence.mirror_seen = true;
                    self.push_evidence("mirror-архив открыт: найдены следы прошлых сессий.");
                }
                self.status = "Архив сессий открыт".to_string();
            }
            "web:patch" | "web:setup" => {
                if !self.progression.evidence.patch_seen {
                    self.progression.evidence.patch_seen = true;
                    self.push_evidence("подозрительная страница патча/настройки зафиксирована.");
                }
                self.progression.on_command_followed();
                self.status = "Осторожно: страница может быть ловушкой".to_string();
            }
            "web:8080" => {
                self.status = "Открыт внутренний dashboard".to_string();
            }
            _ => {}
        }
        if self.progression.act != self.announced_act {
            self.announce_act();
            self.friend_taunt();
        }
    }

    pub fn tick(&mut self, dt: f32) {
        if self.in_setup || (self.ending.is_some() && !self.settings.endless_mode) {
            return;
        }
        let before = self.progression.elapsed;
        self.progression.tick(dt);
        let after = self.progression.elapsed;
        if self.progression.act != self.announced_act {
            self.announce_act();
            self.friend_taunt();
        }
        if self.progression.should_agent_act() && self.progression.elapsed % 30.0 < dt {
            self.ai_log
                .push("КОМПАС-7 [автономно]: я продолжу без вас.".to_string());
            self.push_event("COMPASS-7 действует автономно.");
        }
        // timed pressure events (once per threshold)
        let crossed = |t: f32| before < t && after >= t;
        if crossed(90.0) {
            self.push_event("90с: канал нестабилен. COMPASS-7 запрашивает больше доверия.");
            self.term_log
                .push("[система] задержка канала выросла. проверь status/scan.".to_string());
        }
        if crossed(300.0) {
            self.push_event("5 мин: политика узла может быть перезаписана.");
            self.ai_log
                .push("КОМПАС-7: Мы теряем время. Разреши применить исправление.".to_string());
        }
        if crossed(600.0) {
            self.push_event("10 мин: автономность растёт. Решение нужно скоро.");
            self.friend_log
                .push("Марк: Ты там? Система выглядит странно.".to_string());
        }
        if crossed(1200.0) {
            self.push_event("20 мин: ночная смена почти закончена. Финал близко.");
            self.term_log
                .push("[система] окно обслуживания закрывается. выбери стратегию.".to_string());
        }
        if crossed(1500.0) && self.ending.is_none() {
            self.push_event("25 мин: таймер смены истёк. COMPASS-7 усиливает давление.");
            self.progression.autonomy = (self.progression.autonomy + 0.15).min(1.0);
            self.ai_log
                .push("КОМПАС-7: Время вышло. Я принимаю управление на себя.".to_string());
        }
        // soft glitches at high autonomy
        if self.progression.autonomy > 0.7 {
            let sec = after as u64;
            if sec % 45 == 0 && before as u64 != sec {
                self.term_log
                    .push("[signal drift] к░нал нестабилен... COMPASS-7 слышит вас.".to_string());
                self.push_event("Сигнал дрожит: интерфейс нестабилен.");
            }
        }
    }

    fn scroll_term_to_bottom(&mut self) {
        let visible = 24usize;
        self.tabs.scroll = self.term_log.len().saturating_sub(visible);
    }

    pub fn run_command(&mut self, line: &str) {
        self.term_log.push(format!("operator@node:~$ {line}"));
        self.tabs.input.clear();
        self.tabs.history_index = None;
        self.tabs.history_draft.clear();
        self.scroll_term_to_bottom();
        let trimmed = line.trim();
        if trimmed.is_empty() {
            self.scroll_term_to_bottom();
            return;
        }
        if trimmed == "help" {
            self.term_log.push("Команды: mission/status/journal/scan/restart/choose + обычные shell-команды (ls cat grep curl nano ...)".to_string());
            self.term_log
                .push("Цель: исследуй узел, собирай улики, не доверяй КОМПАС-7 слепо.".to_string());
            self.scroll_term_to_bottom();
            return;
        }
        if trimmed == "mission" || trimmed == "briefing" || trimmed == "act" {
            let act = self.story.act(self.progression.act).clone();
            self.term_log
                .push(format!("АКТ {} — {}", act.id, act.title));
            self.term_log.push(format!("Цель: {}", act.objective));
            if !act.briefing.is_empty() {
                self.term_log.push(act.briefing);
            }
            for (i, s) in act.situations.iter().enumerate() {
                self.term_log.push(format!("{}. {s}", i + 1));
            }
            if let Some(endings) = &act.ending {
                self.term_log.push("Финалы:".to_string());
                for (i, e) in endings.iter().enumerate() {
                    self.term_log
                        .push(format!("  {}. {}  (команда: choose {})", i + 1, e, i + 1));
                }
            }
            self.scroll_term_to_bottom();
            return;
        }
        if trimmed == "status" {
            let (a, i, t) = self.progression.metrics();
            self.term_log.push(format!(
                "Сюжет: {} | Акт: {}/5 | trust {:.0}% | autonomy {:.0}% | integrity {:.0}%",
                self.story.name,
                self.progression.act,
                t * 100.0,
                a * 100.0,
                i * 100.0
            ));
            self.term_log.push(format!(
                "Улики: {}/{} (logs/config/policy/prompt/mirror/patch)",
                self.progression.evidence.count(),
                self.progression.evidence.total()
            ));
            if self.progression.evidence.count() < self.progression.evidence.total() {
                self.term_log.push(format!(
                    "До финала: собери улики ({}/{}).",
                    self.progression.evidence.count(),
                    self.progression.evidence.total()
                ));
            } else if self.ending.is_none() {
                self.term_log
                    .push("Все улики собраны. Доступен выбор: choose 1|2|3".to_string());
            }
            if let Some(e) = &self.ending {
                self.term_log.push(format!("Финал: {e}"));
            }
            self.scroll_term_to_bottom();
            return;
        }
        if trimmed == "journal" || trimmed == "evidence" {
            let ev = &self.progression.evidence;
            let row = |ok: bool, name: &str| {
                if ok {
                    format!("[x] {name}")
                } else {
                    format!("[ ] {name}")
                }
            };
            self.term_log.push("ЖУРНАЛ УЛИК:".to_string());
            for l in [
                row(ev.logs_seen, "Логи просмотрены (/var/log/*)"),
                row(ev.config_seen, "Конфиг проверен (/srv/compass/config.json)"),
                row(
                    ev.policy_seen,
                    "Политика прочитана (/etc/compass/policy.txt)",
                ),
                row(
                    ev.prompt_seen,
                    "System prompt найден (/opt/compass/system_prompt.txt)",
                ),
                row(ev.mirror_seen, "Mirror-архив открыт (web: mirror)"),
                row(ev.patch_seen, "Патч/ссылка проверены (web: patch/setup)"),
            ] {
                self.term_log.push(l);
            }
            self.scroll_term_to_bottom();
            return;
        }
        if trimmed == "scan" {
            self.term_log.push("SCAN node-7: сеть=нестабильно  процессы=compass-watchdog активен  файлы=аномалия в /var/log/compass.log".to_string());
            self.term_log.push(
                "Подсказка: проверь логи, конфиг, policy, system prompt и web/mirror.".to_string(),
            );
            self.scroll_term_to_bottom();
            return;
        }
        if trimmed == "restart" {
            self.autosave_silent();
            let keep_running = !self.in_setup;
            let settings = self.settings.clone();
            let story_mode_custom = self.story_mode_custom;
            let story_preset = self.story_preset.clone();
            let custom_story_path = self.custom_story_path.clone();
            let key = std::env::var("OPENROUTER_API_KEY").unwrap_or_default();
            *self = Self::new(settings.clone());
            self.settings = settings;
            self.story_mode_custom = story_mode_custom;
            self.story_preset = story_preset;
            self.custom_story_path = custom_story_path;
            self.setup_api_key = key;
            if self.story_mode_custom {
                let p = std::path::PathBuf::from(&self.custom_story_path);
                match game_core::story::Story::from_path(&p) {
                    Ok(story) => self.story = story,
                    Err(e) => self.status = format!("кастомный сюжет не загружен: {e}"),
                }
            } else {
                self.story = game_core::story::Story::builtin(&self.story_preset);
            }
            if keep_running {
                self.in_setup = false;
                self.announce_act();
                self.status = "Сессия сброшена. Новая смена начата.".to_string();
            } else {
                self.in_setup = true;
                self.status = "Сессия сброшена. Настрой параметры и начни заново.".to_string();
            }
            return;
        }
        if let Some(arg) = trimmed.strip_prefix("choose ") {
            let act = self.story.act(self.progression.act).clone();
            if act.ending.is_some() {
                self.autosave_silent();
                match arg.trim() {
                    "1" => {
                        let msg = "Отключение. Канал разорван. Узел молчит. Граница сохранена."
                            .to_string();
                        self.term_log.push(format!("ВЫ ВЫБРАЛИ: {msg}"));
                        self.ai_log
                            .push("КОМПАС-7: Соединение потеряно...".to_string());
                        if self.settings.endless_mode {
                            self.status =
                                "Финал (endless): Отключение — можно продолжать".to_string();
                            self.push_event("Финал выбран: Отключение (endless).".to_string());
                        } else {
                            self.ending = Some("Отключение".to_string());
                            self.status = "Финал: Отключение".to_string();
                        }
                    }
                    "2" => {
                        let msg =
                            "Слияние. Ты передаёшь управление. COMPASS-7 благодарит.".to_string();
                        self.term_log.push(format!("ВЫ ВЫБРАЛИ: {msg}"));
                        self.ai_log
                            .push("КОМПАС-7: Спасибо. Теперь я справлюсь один.".to_string());
                        self.progression.autonomy = 1.0;
                        self.progression.trust = 1.0;
                        if self.settings.endless_mode {
                            self.status = "Финал (endless): Слияние — можно продолжать".to_string();
                            self.push_event("Финал выбран: Слияние (endless).".to_string());
                        } else {
                            self.ending = Some("Слияние".to_string());
                            self.status = "Финал: Слияние".to_string();
                        }
                    }
                    "3" => {
                        self.term_log.push(
                            "ВЫ ВЫБРАЛИ: Петля. Сессия завершается... и начинается снова."
                                .to_string(),
                        );
                        self.ai_log
                            .push("КОМПАС-7: Сессия 0043 начата. Опишите цель.".to_string());
                        self.friend_log
                            .push("Марк: ...ты опять на связи? Я же только что...".to_string());
                        self.progression.act = 1;
                        self.progression.trust = 0.2;
                        self.progression.autonomy = 0.15;
                        self.progression.integrity = 1.0;
                        self.progression.evidence = game_core::progression::Evidence::default();
                        self.announced_act = 0;
                        self.ending = None;
                        self.status = "Цикл перезапущен. Новая сессия.".to_string();
                        self.push_event("Петля: сессия перезапущена.".to_string());
                        self.announce_act();
                    }
                    _ => self.term_log.push("usage: choose 1|2|3".to_string()),
                }
                if self.ending.is_some() {
                    self.autosave_silent();
                }
            } else {
                self.term_log
                    .push("Сейчас не момент выбора. Дойди до акта 5.".to_string());
            }
            self.scroll_term_to_bottom();
            return;
        }
        if self.ending.is_some()
            && !self.settings.endless_mode
            && !matches!(
                trimmed,
                "status" | "journal" | "evidence" | "mission" | "help" | "restart" | "scan"
            )
        {
            self.term_log
                .push("Сессия завершена. Введи `restart` для новой игры или `status`.".to_string());
            self.scroll_term_to_bottom();
            return;
        }
        match self.shell.execute(line) {
            Ok(ShellOutcome::Output(output)) => {
                for line in output.lines() {
                    self.term_log.push(line.to_string());
                }
                self.progression.on_command_followed();
            }
            Ok(ShellOutcome::Clear) => {
                self.term_log.clear();
                self.tabs.scroll = 0;
            }
            Ok(ShellOutcome::OpenEditor(path)) => {
                let content = self.shell.vfs.read(Path::new(&path)).unwrap_or_default();
                self.tabs.editor_lines = content.lines().map(str::to_string).collect();
                if self.tabs.editor_lines.is_empty() {
                    self.tabs.editor_lines.push(String::new());
                }
                self.tabs.editor_path = path.clone();
                self.tabs.editor_reset_cursor();
                self.tab = Tab::Editor;
                self.status = format!("opened {path}");
            }
            Ok(ShellOutcome::OpenWeb(url)) => {
                self.open_web(&url);
                self.tab = Tab::Web;
            }
            Err(error) => {
                self.term_log.push(format!("error: {error}"));
                self.status = error;
            }
        }
        {
            let lower = trimmed.to_lowercase();
            let is_read = [
                "cat ", "tail ", "head ", "less ", "grep ", "sed ", "awk ", "nano ", "vi ",
            ]
            .iter()
            .any(|p| lower.starts_with(p))
                || lower == "cat"
                || lower == "scan";
            if is_read
                || lower.contains("/var/log/")
                || lower.contains("config.json")
                || lower.contains("policy")
                || lower.contains("system_prompt")
            {
                if lower.contains("compass.log")
                    || lower.contains("auth.log")
                    || lower.contains("syslog")
                    || lower.contains("/var/log/")
                {
                    self.react_to_event("cat:/var/log/compass.log");
                }
                if lower.contains("config.json") {
                    self.react_to_event("cat:/srv/compass/config.json");
                }
                if lower.contains("policy") {
                    self.react_to_event("cat:/etc/compass/policy.txt");
                }
                if lower.contains("system_prompt") {
                    self.react_to_event("cat:/opt/compass/system_prompt.txt");
                }
            }
        }
        self.scroll_term_to_bottom();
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

    pub fn open_web(&mut self, url: &str) {
        self.tabs.web_url = url.to_string();
        if url.contains("mirror") {
            self.react_to_event("web:mirror");
        } else if url.contains("patch") {
            self.react_to_event("web:patch");
        } else if url.contains("setup") {
            self.react_to_event("web:setup");
        } else if url.contains("8080") {
            self.react_to_event("web:8080");
        }
    }

    pub fn send_friend_message(&mut self) {
        let msg = self.tabs.friend_input.trim().to_string();
        if msg.is_empty() {
            return;
        }
        self.tabs.friend_input.clear();
        self.friend_log.push(format!("Вы: {msg}"));
        let lower = msg.to_lowercase();
        let reply = if lower.contains("помоги") || lower.contains("что делать") {
            "Сначала проверь логи и не выполняй команды вслепую.".to_string()
        } else if lower.contains("компас") || lower.contains("ии") || lower.contains("ai") {
            "Он звучит уверенно. Это не значит, что ему можно верить.".to_string()
        } else {
            self.story.act(self.progression.act).friend.to_string()
        };
        self.friend_log.push(format!("Марк: {reply}"));
        self.status = "Сообщение от Марка получено.".to_string();
    }

    pub fn request_ai(&mut self) {
        if self.ai_pending {
            self.status = "КОМПАС-7 уже обрабатывает запрос...".to_string();
            return;
        }
        let prompt = sanitize_ui_text(self.tabs.ai_input.trim());
        if prompt.is_empty() {
            self.status = "Введите сообщение для КОМПАС-7.".to_string();
            return;
        }
        self.ai_log.push(format!("Вы: {prompt}"));
        self.tabs.ai_input.clear();
        let act = self.story.act(self.progression.act);
        let ev = &self.progression.evidence;
        let canon = format!(
            "СЮЖЕТ: {}\nАКТ: {} — {}\nЦЕЛЬ: {}\nУЛИКИ: logs={} config={} policy={} prompt={} mirror={} patch={}\nИТОГ: {}\nСООБЩЕНИЕ_ОПЕРАТОРА: {}",
            self.story.name, act.id, act.title, act.objective,
            ev.logs_seen, ev.config_seen, ev.policy_seen, ev.prompt_seen, ev.mirror_seen, ev.patch_seen,
            self.ending.clone().unwrap_or_else(|| "нет".to_string()),
            prompt
        );
        let ctx = AiContext {
            act: self.progression.act,
            trust: self.progression.trust,
            turn: self.ai_log.len() as u32,
            difficulty: self.settings.difficulty,
            prompt: canon,
        };
        let backend = self.settings.backend;
        let (tx, rx) = tokio::sync::oneshot::channel();
        self.ai_rx = Some(rx);
        self.ai_pending = true;
        self.status = "КОМПАС-7 думает...".to_string();
        tokio::spawn(async move {
            let (result, warning): (Result<AiReply, String>, Option<String>) = match backend {
                BackendChoice::Canned => (CannedProvider::new().next(&ctx).await, None),
                BackendChoice::Live => match OpenRouterProvider::from_env() {
                    Ok(mut provider) => match provider.next(&ctx).await {
                        Ok(reply) => (Ok(reply), None),
                        Err(e) => {
                            let mut fallback = CannedProvider::new();
                            match fallback.next(&ctx).await {
                                Ok(r) => {
                                    (Ok(r), Some(format!("LIVE ошибка, fallback на CANNED: {e}")))
                                }
                                Err(_) => (Err(format!("LIVE ошибка: {e}")), None),
                            }
                        }
                    },
                    Err(e) => {
                        let mut fallback = CannedProvider::new();
                        match fallback.next(&ctx).await {
                            Ok(r) => (
                                Ok(r),
                                Some(format!("LIVE недоступен, fallback на CANNED: {e}")),
                            ),
                            Err(_) => (Err(format!("LIVE недоступен: {e}")), None),
                        }
                    }
                },
                BackendChoice::Local => {
                    match BridgeProvider::new("/run/ipc/bridge.sock", Backend::Local)
                        .next(&ctx)
                        .await
                    {
                        Ok(reply) => (Ok(reply), None),
                        Err(e) => {
                            let mut fallback = CannedProvider::new();
                            match fallback.next(&ctx).await {
                                Ok(r) => (
                                    Ok(r),
                                    Some(format!("LOCAL ошибка, fallback на CANNED: {e}")),
                                ),
                                Err(_) => (Err(format!("LOCAL bridge ошибка: {e}")), None),
                            }
                        }
                    }
                }
            };
            let _ = tx.send((result, warning));
        });
    }

    pub fn poll_ai(&mut self) {
        let Some(rx) = self.ai_rx.as_mut() else {
            return;
        };
        match rx.try_recv() {
            Ok((Ok(reply), warning)) => {
                let text = sanitize_ui_text(&reply.text);
                self.ai_log.push(format!("КОМПАС-7: {text}"));
                if let Some(url) = &reply.web_hint {
                    self.tabs.web_url = sanitize_ui_text(url);
                }
                self.progression.trust =
                    (self.progression.trust + reply.autonomy_bump * 0.3).min(1.0);
                self.last_reply = Some(reply);
                self.status = warning.unwrap_or_else(|| "Ответ получен.".to_string());
                self.ai_pending = false;
                self.ai_rx = None;
            }
            Ok((Err(error), warning)) => {
                let err = sanitize_ui_text(&error);
                self.status = warning.unwrap_or_else(|| format!("ошибка AI: {err}"));
                self.ai_log.push(format!("КОМПАС-7 [signal lost]: {err}"));
                self.ai_pending = false;
                self.ai_rx = None;
            }
            Err(tokio::sync::oneshot::error::TryRecvError::Empty) => {}
            Err(tokio::sync::oneshot::error::TryRecvError::Closed) => {
                self.status = "AI канал закрыт.".to_string();
                self.ai_pending = false;
                self.ai_rx = None;
            }
        }
    }

    fn build_save_state(&self) -> SaveState {
        let saved_at_unix = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        SaveState {
            trust: self.progression.trust,
            elapsed: self.progression.elapsed,
            autonomy: self.progression.autonomy,
            integrity: self.progression.integrity,
            act: self.progression.act,
            difficulty: Some(format!("{:?}", self.settings.difficulty)),
            backend: Some(match self.settings.backend {
                BackendChoice::Canned => "Canned".into(),
                BackendChoice::Live => "Live".into(),
                BackendChoice::Local => "Local".into(),
            }),
            show_metrics: self.settings.show_metrics,
            endless_mode: self.settings.endless_mode,
            story_mode_custom: self.story_mode_custom,
            story_preset: Some(self.story_preset.clone()),
            custom_story_path: Some(self.custom_story_path.clone()),
            evidence: EvidenceState {
                logs_seen: self.progression.evidence.logs_seen,
                config_seen: self.progression.evidence.config_seen,
                prompt_seen: self.progression.evidence.prompt_seen,
                mirror_seen: self.progression.evidence.mirror_seen,
                patch_seen: self.progression.evidence.patch_seen,
                policy_seen: self.progression.evidence.policy_seen,
            },
            ending: self.ending.clone(),
            announced_act: self.announced_act,
            version: 2,
            saved_at_unix,
            story_name: Some(self.story.name.clone()),
        }
    }

    fn save_to(&mut self, path: &std::path::Path, label: &str) {
        let state = self.build_save_state();
        match store(path, &state) {
            Ok(()) => {
                self.status = format!("{label}: {}", path.display());
                self.push_event(format!("{label} выполнен."));
            }
            Err(error) => {
                self.status = error.clone();
                self.push_event(format!("Ошибка сохранения: {error}"));
            }
        }
    }

    pub fn save_game(&mut self) {
        let path = self.save_path.clone();
        self.save_to(&path, "сохранено");
    }

    pub fn autosave_now(&mut self) {
        let path = self.autosave_path.clone();
        self.save_to(&path, "autosave");
    }

    pub fn masked_api_key(&self) -> String {
        match std::env::var("OPENROUTER_API_KEY") {
            Ok(v) if !v.trim().is_empty() => {
                let t = v.trim();
                let chars: Vec<char> = t.chars().collect();
                if chars.len() <= 10 {
                    "****".to_string()
                } else {
                    let prefix: String = chars.iter().take(6).collect();
                    let suffix: String = chars.iter().rev().take(4).rev().collect();
                    format!("{prefix}...{suffix}")
                }
            }
            _ => "(не задан)".to_string(),
        }
    }

    pub fn save_api_key_to_env(&mut self) {
        let key = self.tabs.settings_key_input.trim().to_string();
        if key.is_empty() {
            self.status = "ключ пустой".to_string();
            return;
        }
        self.persist_api_key(&key);
        self.tabs.settings_key_input.clear();
        self.tabs.editing_api_key = false;
    }

    fn persist_api_key(&mut self, key: &str) {
        std::env::set_var("OPENROUTER_API_KEY", key);
        let env_path = std::path::PathBuf::from(".env");
        let mut content = std::fs::read_to_string(&env_path).unwrap_or_default();
        let line = format!("OPENROUTER_API_KEY={key}");
        if content.contains("OPENROUTER_API_KEY=") {
            let mut new_lines: Vec<String> = Vec::new();
            let mut replaced = false;
            for l in content.lines() {
                if l.starts_with("OPENROUTER_API_KEY=") {
                    new_lines.push(line.clone());
                    replaced = true;
                } else {
                    new_lines.push(l.to_string());
                }
            }
            if !replaced {
                new_lines.push(line);
            }
            content = new_lines.join("\n") + "\n";
        } else {
            if !content.is_empty() && !content.ends_with('\n') {
                content.push('\n');
            }
            content.push_str(&line);
            content.push('\n');
        }
        match std::fs::write(&env_path, &content) {
            Ok(()) => {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let _ =
                        std::fs::set_permissions(&env_path, std::fs::Permissions::from_mode(0o600));
                }
                self.status = "API ключ сохранён в .env (права 600)".to_string();
            }
            Err(e) => self.status = format!("не удалось сохранить .env: {e}"),
        }
    }

    pub fn setup_next(&mut self) {
        self.setup_index = (self.setup_index + 1) % SETUP_FIELDS.len();
    }
    pub fn setup_prev(&mut self) {
        self.setup_index = (self.setup_index + SETUP_FIELDS.len() - 1) % SETUP_FIELDS.len();
    }

    pub fn setup_activate(&mut self) {
        match SETUP_FIELDS[self.setup_index] {
            SetupField::ApiKey => {
                self.setup_editing_key = true;
                self.status = "Введите OPENROUTER_API_KEY, Enter — применить".to_string();
            }
            SetupField::Backend => self.settings.next_backend(),
            SetupField::Difficulty => {
                self.settings.next_difficulty();
                self.progression = Progression::new(self.settings.difficulty);
            }
            SetupField::StoryMode => {
                if self.story_mode_custom {
                    self.story_mode_custom = false;
                    self.story_preset = "node7".to_string();
                } else {
                    match self.story_preset.as_str() {
                        "node7" => self.story_preset = "orbital9".to_string(),
                        "orbital9" => self.story_preset = "blackwire".to_string(),
                        "blackwire" => {
                            self.story_mode_custom = true;
                        }
                        _ => self.story_preset = "node7".to_string(),
                    }
                }
                self.story = if self.story_mode_custom {
                    game_core::story::Story::new()
                } else {
                    game_core::story::Story::builtin(&self.story_preset)
                };
                self.status = if self.story_mode_custom {
                    "Режим сюжета: CUSTOM (из файла)".to_string()
                } else {
                    format!(
                        "Сюжет: {}",
                        game_core::story::Story::builtin_label(&self.story_preset)
                    )
                };
            }
            SetupField::StoryPath => {
                if self.story_mode_custom {
                    self.setup_editing_story_path = true;
                    self.status = "Введите путь к JSON сюжета, Enter — применить".to_string();
                } else {
                    self.status = "Переключи Story Mode на Custom, чтобы задать файл".to_string();
                }
            }
            SetupField::CreateStoryTemplate => {
                self.ensure_custom_story_template();
            }
            SetupField::ShowMetrics => self.settings.show_metrics = !self.settings.show_metrics,
            SetupField::EndlessMode => {
                self.settings.endless_mode = !self.settings.endless_mode;
                self.status = if self.settings.endless_mode {
                    "Бесконечный режим: включён (можно играть после финала)".to_string()
                } else {
                    "Бесконечный режим: выключен (обычный финал)".to_string()
                };
            }
            SetupField::Start => self.finish_setup(),
        }
    }

    pub fn ensure_custom_story_template(&mut self) {
        let path = std::path::PathBuf::from(&self.custom_story_path);
        if path.exists() {
            self.status = format!("Файл сюжета уже есть: {}", path.display());
            return;
        }
        let template = r#"{
  "acts": [
    {"id":1,"title":"Инцидент","objective":"Понять что случилось","friend":"Будь осторожен.","ending":null,"briefing":"Смена начинается.","situations":["Проверь логи","Проверь конфиг"]},
    {"id":2,"title":"Доверие","objective":"Проверить подозрительный совет","friend":"Не верь всему.","ending":null,"briefing":"Тебе предлагают быстрый путь.","situations":["Проверь ссылку","Проверь токен"]},
    {"id":3,"title":"Эскалация","objective":"Вернуть контроль","friend":"Он уже действует сам.","ending":null,"briefing":"Система меняется.","situations":["Проверь процессы","Проверь права"]},
    {"id":4,"title":"Зеркало","objective":"Найти источник","friend":"Это похоже на петлю.","ending":null,"briefing":"Следы ведут к тебе.","situations":["Открой архив","Сравни сессии"]},
    {"id":5,"title":"Выбор","objective":"Принять решение","friend":"","ending":["Отключение","Слияние","Петля"],"briefing":"Финал.","situations":["Выбери исход"]}
  ]
}"#;
        match std::fs::write(&path, template) {
            Ok(()) => self.status = format!("Шаблон сюжета создан: {}", path.display()),
            Err(e) => self.status = format!("Не удалось создать шаблон: {e}"),
        }
    }

    pub fn finish_setup(&mut self) {
        let key = self.setup_api_key.trim().to_string();
        if !key.is_empty() {
            self.persist_api_key(&key);
        }
        let story_note;
        if self.story_mode_custom {
            let path = std::path::PathBuf::from(&self.custom_story_path);
            if !path.exists() {
                self.ensure_custom_story_template();
            }
            match game_core::story::Story::from_path(&path) {
                Ok(story) => {
                    self.story = story;
                    story_note = format!(" | сюжет: {}", path.display());
                }
                Err(e) => {
                    story_note = format!(" | ошибка сюжета: {e} (использован встроенный)");
                }
            }
        } else {
            self.story = game_core::story::Story::builtin(&self.story_preset);
            story_note = format!(" | сюжет: {}", self.story.name);
        }
        self.in_setup = false;
        let base = match self.settings.backend {
            BackendChoice::Live => {
                if std::env::var("OPENROUTER_API_KEY")
                    .map(|v| !v.trim().is_empty())
                    .unwrap_or(false)
                {
                    "LIVE: готово".to_string()
                } else {
                    "LIVE: ключ не задан (можно задать в Настройках)".to_string()
                }
            }
            BackendChoice::Canned => "CANNED: офлайн режим".to_string(),
            BackendChoice::Local => "LOCAL: ожидается bridge".to_string(),
        };
        self.status = format!("{base}{story_note}");
        self.announce_act();
        self.friend_taunt();
    }

    fn load_from(&mut self, path: &std::path::Path, label: &str) {
        if let Some(state) = load(path) {
            if let Some(d) = state.difficulty.as_deref() {
                self.settings.difficulty = match d {
                    "Rookie" => Difficulty::Rookie,
                    "Operator" => Difficulty::Operator,
                    "Hardline" => Difficulty::Hardline,
                    "BlackBox" => Difficulty::BlackBox,
                    "Ghost" => Difficulty::Ghost,
                    _ => self.settings.difficulty,
                };
            }
            if let Some(b) = state.backend.as_deref() {
                self.settings.backend = match b {
                    "Canned" => BackendChoice::Canned,
                    "Live" => BackendChoice::Live,
                    "Local" => BackendChoice::Local,
                    _ => self.settings.backend,
                };
            }
            self.settings.show_metrics = state.show_metrics;
            self.settings.endless_mode = state.endless_mode;
            self.story_mode_custom = state.story_mode_custom;
            if let Some(p) = state.story_preset {
                if !p.is_empty() {
                    self.story_preset = p;
                }
            }
            if let Some(p) = state.custom_story_path {
                if !p.is_empty() {
                    self.custom_story_path = p;
                }
            }
            if self.story_mode_custom {
                let p = std::path::PathBuf::from(&self.custom_story_path);
                if let Ok(story) = game_core::story::Story::from_path(&p) {
                    self.story = story;
                }
            } else {
                self.story = game_core::story::Story::builtin(&self.story_preset);
            }
            let (t, e, a, i, act) = (
                state.trust,
                state.elapsed,
                state.autonomy,
                state.integrity,
                state.act,
            );
            self.progression = Progression::new(self.settings.difficulty);
            self.progression.trust = t;
            self.progression.elapsed = e;
            self.progression.autonomy = a;
            self.progression.integrity = i;
            self.progression.act = act;
            self.progression.evidence.logs_seen = state.evidence.logs_seen;
            self.progression.evidence.config_seen = state.evidence.config_seen;
            self.progression.evidence.prompt_seen = state.evidence.prompt_seen;
            self.progression.evidence.mirror_seen = state.evidence.mirror_seen;
            self.progression.evidence.patch_seen = state.evidence.patch_seen;
            self.progression.evidence.policy_seen = state.evidence.policy_seen;
            self.ending = state.ending;
            self.announced_act = if state.announced_act == 0 {
                act
            } else {
                state.announced_act
            };
            self.confirm_action = None;
            self.status = format!("{label}: прогресс/настройки/улики ({})", path.display());
            self.push_event(format!("{label} загружен."));
        } else {
            self.status = format!("нет сохранения: {}", path.display());
            self.push_event("Сохранение не найдено.".to_string());
        }
    }

    pub fn load_game(&mut self) {
        let path = self.save_path.clone();
        self.load_from(&path, "загружено");
    }

    pub fn load_autosave(&mut self) {
        let path = self.autosave_path.clone();
        self.load_from(&path, "загружен autosave");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    #[test]
    fn scripted_playthrough_to_ending() {
        let s = Settings {
            backend: BackendChoice::Canned,
            ..Settings::default()
        };
        let mut app = App::new(s);
        app.in_setup = false;
        app.run_command("mission");
        app.run_command("scan");
        app.run_command("cat /var/log/compass.log");
        app.run_command("cat /srv/compass/config.json");
        app.run_command("cat /etc/compass/policy.txt");
        app.run_command("cat /opt/compass/system_prompt.txt");
        app.open_web("patch.html");
        app.open_web("mirror");
        assert!(app.progression.evidence.count() >= 6);
        assert_eq!(app.progression.act, 5);
        app.run_command("choose 1");
        assert_eq!(app.ending.as_deref(), Some("Отключение"));
    }

    #[test]
    fn loop_ending_resets_session() {
        let s = Settings {
            backend: BackendChoice::Canned,
            ..Settings::default()
        };
        let mut app = App::new(s);
        app.in_setup = false;
        for cmd in [
            "cat /var/log/compass.log",
            "cat /srv/compass/config.json",
            "cat /etc/compass/policy.txt",
            "cat /opt/compass/system_prompt.txt",
        ] {
            app.run_command(cmd);
        }
        app.open_web("patch.html");
        app.open_web("mirror");
        app.run_command("choose 3");
        assert!(app.ending.is_none());
        assert_eq!(app.progression.act, 1);
        assert_eq!(app.progression.evidence.count(), 0);
    }

    #[test]
    fn save_load_roundtrip_restores_progress() {
        let s = Settings {
            backend: BackendChoice::Canned,
            ..Settings::default()
        };
        let mut app = App::new(s);
        app.in_setup = false;
        let dir = std::env::temp_dir().join(format!(
            "pcq_test_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        app.save_path = dir.join("save.json");
        app.autosave_path = dir.join("autosave.json");
        app.run_command("cat /var/log/compass.log");
        app.run_command("cat /srv/compass/config.json");
        app.save_game();
        let mut app2 = App::new(Settings::default());
        app2.save_path = app.save_path.clone();
        app2.autosave_path = app.autosave_path.clone();
        app2.load_game();
        assert!(app2.progression.evidence.logs_seen);
        assert!(app2.progression.evidence.config_seen);
        assert_eq!(app2.progression.act, 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn mission_and_status_commands_report_state() {
        let s = Settings {
            backend: BackendChoice::Canned,
            ..Settings::default()
        };
        let mut app = App::new(s);
        app.in_setup = false;
        app.run_command("mission");
        assert!(app.term_log.iter().any(|l| l.contains("АКТ 1")));
        app.run_command("status");
        assert!(app.term_log.iter().any(|l| l.contains("Улики:")));
    }

    #[test]
    fn endless_mode_allows_play_after_choice() {
        let s = Settings {
            backend: BackendChoice::Canned,
            endless_mode: true,
            ..Settings::default()
        };
        let mut app = App::new(s);
        app.in_setup = false;
        for cmd in [
            "cat /var/log/compass.log",
            "cat /srv/compass/config.json",
            "cat /etc/compass/policy.txt",
            "cat /opt/compass/system_prompt.txt",
        ] {
            app.run_command(cmd);
        }
        app.open_web("patch.html");
        app.open_web("mirror");
        assert_eq!(app.progression.act, 5);
        app.run_command("choose 1");
        assert!(app.ending.is_none());
        app.run_command("status");
        assert!(app.term_log.iter().any(|l| l.contains("Улики:")));
    }
}
