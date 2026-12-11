mod app;
mod render;
mod settings;
mod tabs;

use app::App;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use game_core::progression::Progression;
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use settings::Settings;
use std::io;
use std::time::{Duration, Instant};
use tabs::Tab;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    if std::env::args().any(|arg| arg == "--selftest") {
        let mut settings = Settings::default();
        settings.backend = crate::settings::BackendChoice::Canned;
        let mut app = App::new(settings);
        app.settings.backend = crate::settings::BackendChoice::Canned;
        app.tabs.ai_input = "status".to_string();
        app.request_ai();
        for _ in 0..50 {
            app.poll_ai();
            if !app.ai_pending {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
        assert!(app.ai_log.iter().any(|l| l.contains("КОМПАС-7")));
        println!("selftest ok");
        return Ok(());
    }

    if std::env::args().any(|arg| arg == "--headless") {
        use std::io::BufRead;
        let backend = if std::env::args().any(|a| a == "--live") {
            crate::settings::BackendChoice::Live
        } else if std::env::args().any(|a| a == "--local") {
            crate::settings::BackendChoice::Local
        } else {
            crate::settings::BackendChoice::Canned
        };
        let settings = crate::settings::Settings {
            backend,
            ..Settings::default()
        };
        let mut app = App::new(settings);
        app.in_setup = false;
        app.status = match backend {
            crate::settings::BackendChoice::Canned => "CANNED: офлайн режим (headless)".to_string(),
            crate::settings::BackendChoice::Live => "LIVE: headless".to_string(),
            crate::settings::BackendChoice::Local => "LOCAL: headless".to_string(),
        };
        app.announce_act();
        println!("=== NODE-7 HEADLESS ===");
        println!("commands: shell commands, /ai <msg>, /friend <msg>, /web <url>, /status, /journal, /save, /load, /autosave, /events, /quit");
        for l in &app.term_log {
            println!("{l}");
        }
        println!("> status: {}", app.status);
        println!("status: {}", app.status);
        let stdin = std::io::stdin();
        for line in stdin.lock().lines() {
            let line = line?;
            let line = line.trim().to_string();
            if line.is_empty() {
                continue;
            }
            if line == "/quit" || line == "/exit" {
                break;
            }
            let before = app.term_log.len();
            let ai_before = app.ai_log.len();
            let friend_before = app.friend_log.len();
            let ev_before = app.events.len();
            if let Some(msg) = line.strip_prefix("/ai ") {
                app.tabs.ai_input = msg.to_string();
                app.request_ai();
                for _ in 0..100 {
                    app.poll_ai();
                    if !app.ai_pending {
                        break;
                    }
                    tokio::time::sleep(std::time::Duration::from_millis(20)).await;
                }
            } else if let Some(msg) = line.strip_prefix("/friend ") {
                app.tabs.friend_input = msg.to_string();
                app.send_friend_message();
            } else if let Some(url) = line.strip_prefix("/web ") {
                app.open_web(url.trim());
                println!("[web] {}", app.tabs.web_url);
            } else if line == "/status" {
                let (a, i, t) = app.progression.metrics();
                println!("[status] act={} trust={:.0}% auto={:.0}% int={:.0}% evidence={}/{} ending={:?}", app.progression.act, t*100.0,a*100.0,i*100.0, app.progression.evidence.count(), app.progression.evidence.total(), app.ending);
            } else if line == "/journal" {
                let ev = &app.progression.evidence;
                println!(
                    "[journal] logs={} config={} policy={} prompt={} mirror={} patch={}",
                    ev.logs_seen,
                    ev.config_seen,
                    ev.policy_seen,
                    ev.prompt_seen,
                    ev.mirror_seen,
                    ev.patch_seen
                );
            } else if line == "/save" {
                app.save_game();
                println!("[save] {}", app.status);
            } else if line == "/load" {
                app.load_game();
                println!("[load] {}", app.status);
            } else if line == "/autosave" {
                app.load_autosave();
                println!("[load] {}", app.status);
            } else if line == "/events" {
                for e in app.events.iter().rev().take(8).rev() {
                    println!("[event] {e}");
                }
            } else {
                app.run_command(&line);
            }
            for l in app.term_log.iter().skip(before) {
                println!("{l}");
            }
            for l in app.ai_log.iter().skip(ai_before) {
                println!("{l}");
            }
            for l in app.friend_log.iter().skip(friend_before) {
                println!("{l}");
            }
            for e in app.events.iter().skip(ev_before) {
                println!("[event] {e}");
            }
            println!("> status: {}", app.status);
        }
        return Ok(());
    }

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    let mut app = App::new(Settings::default());

    let mut last_tick = Instant::now();
    loop {
        app.poll_ai();
        terminal.draw(|frame| render::draw(frame, &app))?;

        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
                    break;
                }
                if key.code == KeyCode::F(1) {
                    app.show_help = !app.show_help;
                    continue;
                }
                if app.in_setup {
                    if app.setup_editing_key {
                        match key.code {
                            KeyCode::Enter => {
                                app.setup_editing_key = false;
                                app.status =
                                    "API ключ принят (будет сохранён при старте)".to_string();
                            }
                            KeyCode::Esc => {
                                app.setup_editing_key = false;
                                app.status = "Ввод ключа отменён".to_string();
                            }
                            KeyCode::Backspace => {
                                app.setup_api_key.pop();
                            }
                            KeyCode::Char(c) => app.setup_api_key.push(c),
                            _ => {}
                        }
                    } else if app.setup_editing_story_path {
                        match key.code {
                            KeyCode::Enter => {
                                app.setup_editing_story_path = false;
                                app.status = format!("Путь сюжета: {}", app.custom_story_path);
                            }
                            KeyCode::Esc => {
                                app.setup_editing_story_path = false;
                                app.status = "Ввод пути отменён".to_string();
                            }
                            KeyCode::Backspace => {
                                app.custom_story_path.pop();
                            }
                            KeyCode::Char(c) => app.custom_story_path.push(c),
                            _ => {}
                        }
                    } else {
                        match key.code {
                            KeyCode::Up => app.setup_prev(),
                            KeyCode::Down => app.setup_next(),
                            KeyCode::Enter => app.setup_activate(),
                            KeyCode::Char('q') => break,
                            _ => {}
                        }
                    }
                    continue;
                }
                let editing_key = app.tab == Tab::Settings && app.tabs.editing_api_key;
                if key.code == KeyCode::Char('q')
                    && matches!(app.tab, Tab::Web | Tab::Settings)
                    && !editing_key
                {
                    break;
                }
                if !editing_key
                    && (key.code == KeyCode::Tab
                        || (key.code == KeyCode::Right && app.tab != Tab::Editor))
                {
                    app.next_tab();
                    continue;
                }
                if !editing_key
                    && (key.code == KeyCode::BackTab
                        || (key.code == KeyCode::Left && app.tab != Tab::Editor))
                {
                    app.prev_tab();
                    continue;
                }
                if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('s') {
                    if app.tab == Tab::Editor {
                        let path = app.tabs.editor_path.clone();
                        app.save_editor(&path);
                    } else {
                        app.save_game();
                    }
                    continue;
                }
                match app.tab {
                    Tab::Terminal => match key.code {
                        KeyCode::Enter => {
                            let line = app.tabs.input.clone();
                            app.run_command(&line);
                        }
                        KeyCode::Backspace => {
                            app.tabs.input.pop();
                        }
                        KeyCode::PageUp => {
                            app.tabs.scroll = app.tabs.scroll.saturating_sub(5);
                        }
                        KeyCode::PageDown => {
                            let max = app.term_log.len().saturating_sub(5);
                            app.tabs.scroll = (app.tabs.scroll + 5).min(max);
                        }
                        KeyCode::Up => {
                            if app.shell.history.is_empty() {
                                continue;
                            }
                            let idx = match app.tabs.history_index {
                                None => {
                                    app.tabs.history_draft = app.tabs.input.clone();
                                    app.shell.history.len().saturating_sub(1)
                                }
                                Some(i) => i.saturating_sub(1),
                            };
                            app.tabs.history_index = Some(idx);
                            app.tabs.input = app.shell.history[idx].clone();
                        }
                        KeyCode::Down => {
                            if let Some(i) = app.tabs.history_index {
                                let next = i + 1;
                                if next < app.shell.history.len() {
                                    app.tabs.history_index = Some(next);
                                    app.tabs.input = app.shell.history[next].clone();
                                } else {
                                    app.tabs.history_index = None;
                                    app.tabs.input = app.tabs.history_draft.clone();
                                }
                            }
                        }
                        KeyCode::Char(character) => app.tabs.input.push(character),
                        _ => {}
                    },
                    Tab::Editor => match key.code {
                        KeyCode::Up => app.tabs.editor_move_up(),
                        KeyCode::Down => app.tabs.editor_move_down(),
                        KeyCode::Left => app.tabs.editor_move_left(),
                        KeyCode::Right => app.tabs.editor_move_right(),
                        KeyCode::Home => app.tabs.editor_home(),
                        KeyCode::End => app.tabs.editor_end(),
                        KeyCode::Enter => app.tabs.editor_enter(),
                        KeyCode::Backspace => app.tabs.editor_backspace(),
                        KeyCode::Delete => app.tabs.editor_delete(),
                        KeyCode::Char(character) => app.tabs.editor_insert(character),
                        _ => {}
                    },
                    Tab::AiChat => match key.code {
                        KeyCode::Enter => app.request_ai(),
                        KeyCode::Backspace => {
                            app.tabs.ai_input.pop();
                        }
                        KeyCode::PageUp => {
                            app.tabs.ai_scroll = app.tabs.ai_scroll.saturating_sub(5);
                        }
                        KeyCode::PageDown => {
                            app.tabs.ai_scroll = app.tabs.ai_scroll.saturating_add(5);
                        }
                        KeyCode::Char(character) => app.tabs.ai_input.push(character),
                        _ => {}
                    },
                    Tab::FriendChat => match key.code {
                        KeyCode::Enter => app.send_friend_message(),
                        KeyCode::Backspace => {
                            app.tabs.friend_input.pop();
                        }
                        KeyCode::PageUp => {
                            app.tabs.friend_scroll = app.tabs.friend_scroll.saturating_sub(5);
                        }
                        KeyCode::PageDown => {
                            app.tabs.friend_scroll = app.tabs.friend_scroll.saturating_add(5);
                        }
                        KeyCode::Char(character) => app.tabs.friend_input.push(character),
                        _ => {}
                    },
                    Tab::Settings => {
                        if app.tabs.editing_api_key {
                            match key.code {
                                KeyCode::Enter => app.save_api_key_to_env(),
                                KeyCode::Esc => {
                                    app.tabs.editing_api_key = false;
                                    app.tabs.settings_key_input.clear();
                                    app.status = "ввод ключа отменён".to_string();
                                }
                                KeyCode::Backspace => {
                                    app.tabs.settings_key_input.pop();
                                }
                                KeyCode::Char(character) => {
                                    app.tabs.settings_key_input.push(character)
                                }
                                _ => {}
                            }
                        } else {
                            match key.code {
                                KeyCode::Char('k') => {
                                    app.confirm_action = None;
                                    app.tabs.editing_api_key = true;
                                    app.tabs.settings_key_input.clear();
                                    app.status =
                                        "введите OPENROUTER_API_KEY и нажмите Enter".to_string();
                                }
                                KeyCode::Char('m') => {
                                    app.confirm_action = None;
                                    app.settings.show_metrics = !app.settings.show_metrics;
                                }
                                KeyCode::Char('b') => {
                                    app.confirm_action = None;
                                    app.settings.next_backend();
                                }
                                KeyCode::Char('d') => {
                                    if app.confirm_action.as_deref() == Some("difficulty") {
                                        app.settings.next_difficulty();
                                        app.progression = Progression::new(app.settings.difficulty);
                                        app.confirm_action = None;
                                        app.status = format!(
                                            "Сложность изменена (прогресс сброшен): {:?}",
                                            app.settings.difficulty
                                        );
                                    } else {
                                        app.confirm_action = Some("difficulty".to_string());
                                        app.status =
                                            "Нажми d ещё раз: смена сложности сбросит прогресс."
                                                .to_string();
                                    }
                                }
                                KeyCode::Char('s') => {
                                    app.confirm_action = None;
                                    app.save_game();
                                }
                                KeyCode::Char('l') => {
                                    if app.confirm_action.as_deref() == Some("load") {
                                        app.autosave_now();
                                        app.load_game();
                                        app.confirm_action = None;
                                    } else {
                                        app.confirm_action = Some("load".to_string());
                                        app.status = "Нажми l ещё раз для загрузки сохранения (текущая сессия будет перезаписана).".to_string();
                                    }
                                }
                                KeyCode::Char('a') => {
                                    if app.confirm_action.as_deref() == Some("load_auto") {
                                        app.load_autosave();
                                        app.confirm_action = None;
                                    } else {
                                        app.confirm_action = Some("load_auto".to_string());
                                        app.status =
                                            "Нажми a ещё раз для загрузки AUTOSAVE.".to_string();
                                    }
                                }
                                _ => {
                                    app.confirm_action = None;
                                }
                            }
                        }
                    }
                    Tab::Web => match key.code {
                        KeyCode::Char('h') => {
                            app.open_web("index");
                            app.tabs.web_scroll = 0;
                        }
                        KeyCode::Char('p') => {
                            app.open_web("patch.html");
                            app.tabs.web_scroll = 0;
                        }
                        KeyCode::Char('m') => {
                            app.open_web("mirror.html");
                            app.tabs.web_scroll = 0;
                        }
                        KeyCode::Char('d') => {
                            app.open_web("localhost:8080");
                            app.tabs.web_scroll = 0;
                        }
                        KeyCode::Char('s') => {
                            app.open_web("status.html");
                            app.tabs.web_scroll = 0;
                        }
                        KeyCode::Char('t') => {
                            app.open_web("tickets.html");
                            app.tabs.web_scroll = 0;
                        }
                        KeyCode::Char('o') => {
                            app.open_web("policy.html");
                            app.tabs.web_scroll = 0;
                        }
                        KeyCode::Char('u') => {
                            app.open_web("setup.html");
                            app.tabs.web_scroll = 0;
                        }
                        KeyCode::PageUp => {
                            app.tabs.web_scroll = app.tabs.web_scroll.saturating_sub(5);
                        }
                        KeyCode::PageDown => {
                            app.tabs.web_scroll = app.tabs.web_scroll.saturating_add(5);
                        }
                        KeyCode::Up => {
                            app.tabs.web_scroll = app.tabs.web_scroll.saturating_sub(1);
                        }
                        KeyCode::Down => {
                            app.tabs.web_scroll = app.tabs.web_scroll.saturating_add(1);
                        }
                        _ => {}
                    },
                }
            }
        }

        let now = Instant::now();
        let elapsed = now.duration_since(last_tick).as_secs_f32();
        if elapsed >= 1.0 {
            app.tick(elapsed);
            last_tick = now;
        }
    }

    disable_raw_mode()?;
    execute!(io::stdout(), LeaveAlternateScreen)?;
    Ok(())
}
