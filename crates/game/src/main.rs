mod app;
mod render;
mod settings;
mod tabs;

use app::App;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen};
use game_core::progression::Progression;
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use settings::Settings;
use std::io;
use std::time::{Duration, Instant};
use tabs::Tab;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::args().any(|arg| arg == "--selftest") {
        let mut app = App::new(Settings::default());
        app.ask_ai().await;
        assert!(!app.ai_log.is_empty());
        println!("selftest ok");
        return Ok(());
    }

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    let mut app = App::new(Settings::default());
    app.load_game();

    let mut last_tick = Instant::now();
    loop {
        terminal.draw(|frame| render::draw(frame, &app))?;

        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
                    break;
                }
                if key.code == KeyCode::Tab {
                    app.next_tab();
                    continue;
                }
                if key.code == KeyCode::BackTab {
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
                if key.code == KeyCode::Char('q') && app.tab != Tab::Editor {
                    break;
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
                        KeyCode::Char(character) => app.tabs.input.push(character),
                        _ => {}
                    },
                    Tab::Editor => match key.code {
                        KeyCode::Enter => app.tabs.editor_lines.push(String::new()),
                        KeyCode::Backspace => {
                            if let Some(line) = app.tabs.editor_lines.last_mut() {
                                if line.pop().is_none() && app.tabs.editor_lines.len() > 1 {
                                    app.tabs.editor_lines.pop();
                                }
                            }
                        }
                        KeyCode::Char(character) => {
                            if let Some(line) = app.tabs.editor_lines.last_mut() {
                                line.push(character);
                            }
                        }
                        _ => {}
                    },
                    Tab::AiChat => {
                        if key.code == KeyCode::Enter {
                            app.ask_ai().await;
                        }
                    }
                    Tab::FriendChat => {
                        if key.code == KeyCode::Enter {
                            app.friend_taunt();
                        }
                    }
                    Tab::Settings => match key.code {
                        KeyCode::Char('m') => app.settings.show_metrics = !app.settings.show_metrics,
                        KeyCode::Char('b') => app.settings.next_backend(),
                        KeyCode::Char('d') => {
                            app.settings.next_difficulty();
                            app.progression = Progression::new(app.settings.difficulty);
                        }
                        KeyCode::Char('s') => app.save_game(),
                        KeyCode::Char('l') => app.load_game(),
                        _ => {}
                    },
                    Tab::Web => {
                        if key.code == KeyCode::Char('h') {
                            app.tabs.web_url = "index".to_string();
                        }
                    }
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
