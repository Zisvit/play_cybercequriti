use crate::app::App;
use crate::settings::BackendChoice;
use crate::tabs::{Tab, TAB_ORDER};
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph};
use ratatui::Frame;

pub fn draw(frame: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(1), Constraint::Length(2)])
        .split(frame.area());
    draw_tabs(frame, chunks[0], app);
    draw_body(frame, chunks[1], app);
    draw_status(frame, chunks[2], app);
}

fn draw_tabs(frame: &mut Frame, area: Rect, app: &App) {
    let spans: Vec<Span> = TAB_ORDER
        .iter()
        .map(|tab| {
            let style = if *tab == app.tab {
                Style::default()
                    .bg(Color::DarkGray)
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::Gray)
            };
            Span::styled(format!(" {} ", tab.title()), style)
        })
        .collect();
    frame.render_widget(Paragraph::new(Line::from(spans)), area);
}

fn draw_body(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::default().borders(Borders::ALL).title(app.tab.title());
    let inner = block.inner(area);
    frame.render_widget(block, area);
    match app.tab {
        Tab::Terminal => {
            let mut lines: Vec<Line> = app
                .term_log
                .iter()
                .skip(app.tabs.scroll)
                .map(|line| Line::from(line.clone()))
                .collect();
            lines.push(Line::from(vec![
                Span::styled("operator@node:~$ ", Style::default().fg(Color::Green)),
                Span::raw(app.tabs.input.clone()),
            ]));
            frame.render_widget(Paragraph::new(lines), inner);
        }
        Tab::AiChat | Tab::FriendChat => {
            let log = if app.tab == Tab::AiChat {
                &app.ai_log
            } else {
                &app.friend_log
            };
            let items: Vec<ListItem> = log.iter().map(|line| ListItem::new(line.clone())).collect();
            frame.render_widget(List::new(items), inner);
        }
        Tab::Editor => {
            let lines: Vec<Line> = app
                .tabs
                .editor_lines
                .iter()
                .enumerate()
                .map(|(index, line)| Line::from(format!("{:4} | {}", index + 1, line)))
                .collect();
            frame.render_widget(Paragraph::new(lines), inner);
        }
        Tab::Web => {
            let page = if app.tabs.web_url.contains("8080") {
                let metrics = if app.settings.show_metrics {
                    let (autonomy, integrity, trust) = app.progression.metrics();
                    format!(
                        "автономия {autonomy:.2} | целостность {integrity:.2} | доверие {trust:.2}"
                    )
                } else {
                    "метрики скрыты".to_string()
                };
                format!("DASHBOARD / localhost:8080\n{metrics}\n{}", app.status)
            } else if app.tabs.web_url.contains("mirror") {
                app.story.page("mirror").to_string()
            } else if app.tabs.web_url.contains("patch") {
                app.story.page("patch").to_string()
            } else {
                app.story.page("index").to_string()
            };
            frame.render_widget(Paragraph::new(page), inner);
        }
        Tab::Settings => {
            let backend = match app.settings.backend {
                BackendChoice::Canned => "CANNED",
                BackendChoice::Live => "LIVE",
                BackendChoice::Local => "LOCAL",
            };
            let text = format!(
                "show_metrics ... [{}]\ndifficulty .... {:?}\nbackend ....... {}\n\nb — следующий бэкенд\nd — сложность\nm — метрики\ns — сохранить\nl — загрузить",
                if app.settings.show_metrics { "x" } else { " " },
                app.settings.difficulty,
                backend
            );
            frame.render_widget(Paragraph::new(text), inner);
        }
    }
}

fn draw_status(frame: &mut Frame, area: Rect, app: &App) {
    let act = app.story.act(app.progression.act);
    let text = format!("{} | {} | {}", app.status, act.title, act.objective);
    frame.render_widget(Paragraph::new(text), area);
}
