use crate::app::App;
use crate::settings::BackendChoice;
use crate::tabs::{Tab, TAB_ORDER};
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph, Wrap};
use ratatui::Frame;

const BG: Color = Color::Rgb(14, 18, 22);
const PANEL: Color = Color::Rgb(24, 30, 36);
const DIM: Color = Color::Rgb(90, 100, 110);
const ACCENT: Color = Color::Rgb(0, 220, 180);
const WARN: Color = Color::Rgb(255, 170, 70);
const BAD: Color = Color::Rgb(255, 95, 95);

pub fn draw(frame: &mut Frame, app: &App) {
    if app.in_setup {
        draw_setup(frame, app);
        if app.show_help {
            draw_help_overlay(frame, app);
        }
        return;
    }
    let root = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(4),
            Constraint::Min(1),
            Constraint::Length(4),
        ])
        .split(frame.area());
    draw_header(frame, root[0], app);
    draw_body(frame, root[1], app);
    draw_status(frame, root[2], app);
    if let Some(end) = &app.ending {
        draw_ending_overlay(frame, app, end);
    }
    if app.show_help {
        draw_help_overlay(frame, app);
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

fn draw_help_overlay(frame: &mut Frame, _app: &App) {
    let area = centered_rect(70, 70, frame.area());
    let block = Block::default()
        .borders(Borders::ALL)
        .title(Span::styled(
            " ПОМОЩЬ / F1 закрыть ",
            Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
        ))
        .border_style(Style::default().fg(ACCENT))
        .style(Style::default().bg(Color::Rgb(18, 24, 30)));
    let lines = vec![
        Line::from(Span::styled(
            "ЦЕЛЬ",
            Style::default().fg(WARN).add_modifier(Modifier::BOLD),
        )),
        Line::from(" Ты оператор node-7. Разберись в инциденте и реши судьбу COMPASS-7."),
        Line::from(""),
        Line::from(Span::styled(
            "ЧТО ДЕЛАТЬ",
            Style::default().fg(WARN).add_modifier(Modifier::BOLD),
        )),
        Line::from(" 1) Терминал: изучай /var/log, /srv/compass, /etc/compass, /opt/compass"),
        Line::from(" 2) Web: открывай status/tickets/patch/policy/setup/mirror/dashboard"),
        Line::from(" 3) AI-чат: задавай вопросы, но проверяй ответы"),
        Line::from(" 4) Собери улики (journal) и дойди до акта 5 -> choose 1|2|3"),
        Line::from(""),
        Line::from(Span::styled(
            "КОМАНДЫ",
            Style::default().fg(WARN).add_modifier(Modifier::BOLD),
        )),
        Line::from(" mission  status  journal  scan  restart  choose 1|2|3"),
        Line::from(" ls/cd/cat/grep/tail/head/curl/nano/echo/... (виртуальная песочница)"),
        Line::from(""),
        Line::from(Span::styled(
            "КЛАВИШИ",
            Style::default().fg(WARN).add_modifier(Modifier::BOLD),
        )),
        Line::from(" Tab/←/→ вкладки (в редакторе ←/→ курсор) | ↑/↓ история/курсор | PgUp/PgDn прокрутка | F1 помощь"),
        Line::from(
            " Редактор: ↑/↓/←/→ курсор, Home/End, Enter разделить, Backspace/Delete, Ctrl+S",
        ),
        Line::from(""),
        Line::from(Span::styled(
            "Режимы: CANNED офлайн, LIVE через OpenRouter, LOCAL bridge.",
            Style::default().fg(DIM),
        )),
    ];
    frame.render_widget(
        Paragraph::new(lines)
            .block(block)
            .wrap(Wrap { trim: false }),
        area,
    );
}

fn draw_ending_overlay(frame: &mut Frame, app: &App, end: &str) {
    let area = centered_rect(60, 40, frame.area());
    let block = Block::default()
        .borders(Borders::ALL)
        .title(Span::styled(
            " ИТОГ СЕССИИ ",
            Style::default().fg(WARN).add_modifier(Modifier::BOLD),
        ))
        .border_style(Style::default().fg(WARN))
        .style(Style::default().bg(Color::Rgb(20, 18, 18)));
    let (a, i, t) = app.progression.metrics();
    let lines = vec![
        Line::from(Span::styled(
            format!("Финал: {end}"),
            Style::default().fg(WARN).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(format!("Сюжет: {}", app.story.name)),
        Line::from(format!(
            "Акт: {}/5   Улики: {}/{}",
            app.progression.act,
            app.progression.evidence.count(),
            app.progression.evidence.total()
        )),
        Line::from(format!(
            "Trust: {:.0}%   Autonomy: {:.0}%   Integrity: {:.0}%",
            t * 100.0,
            a * 100.0,
            i * 100.0
        )),
        Line::from(""),
        Line::from(Span::styled(
            "Введи `restart` в терминале для новой игры.",
            Style::default().fg(ACCENT),
        )),
        Line::from(Span::styled(
            "`status` / `journal` — посмотреть итог.",
            Style::default().fg(DIM),
        )),
    ];
    frame.render_widget(
        Paragraph::new(lines)
            .block(block)
            .wrap(Wrap { trim: false })
            .alignment(Alignment::Center),
        area,
    );
}

fn draw_header(frame: &mut Frame, area: Rect, app: &App) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Length(3)])
        .split(area);
    let banner = Paragraph::new(Line::from(vec![
        Span::styled("  ◢◤ ", Style::default().fg(ACCENT)),
        Span::styled(
            "COMPASS-7",
            Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            "  //  NODE-7 REMOTE MAINTENANCE  //  ",
            Style::default().fg(DIM),
        ),
        Span::styled("night shift", Style::default().fg(WARN)),
        Span::styled("  ◥◣", Style::default().fg(ACCENT)),
    ]))
    .style(Style::default().bg(BG));
    frame.render_widget(banner, rows[0]);

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(40), Constraint::Length(30)])
        .split(rows[1]);
    let tabs: Vec<Span> = TAB_ORDER
        .iter()
        .enumerate()
        .flat_map(|(i, tab)| {
            let active = *tab == app.tab;
            let label = format!(" {}·{} ", i + 1, tab.title());
            let style = if active {
                Style::default()
                    .fg(Color::Black)
                    .bg(ACCENT)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::Rgb(160, 170, 180)).bg(PANEL)
            };
            vec![Span::styled(label, style), Span::raw(" ")]
        })
        .collect();
    frame.render_widget(
        Paragraph::new(Line::from(tabs)).block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Rgb(50, 80, 85)))
                .style(Style::default().bg(BG)),
        ),
        cols[0],
    );

    let (a, i, t) = app.progression.metrics();
    let mode = match app.settings.backend {
        BackendChoice::Canned => "CANNED",
        BackendChoice::Live => "LIVE",
        BackendChoice::Local => "LOCAL",
    };
    let right = Paragraph::new(vec![
        Line::from(vec![
            Span::styled(" MODE ", Style::default().fg(DIM)),
            Span::styled(mode, Style::default().fg(WARN).add_modifier(Modifier::BOLD)),
            Span::styled("  ACT ", Style::default().fg(DIM)),
            Span::styled(
                app.progression.act.to_string(),
                Style::default().fg(Color::White),
            ),
        ]),
        Line::from(vec![
            Span::styled(" TRUST ", Style::default().fg(DIM)),
            Span::styled(
                format!("{:.0}%", t * 100.0),
                Style::default().fg(if t > 0.6 { BAD } else { Color::Green }),
            ),
            Span::styled(
                if app.settings.show_metrics {
                    format!("  A{:.0}% I{:.0}%", a * 100.0, i * 100.0)
                } else {
                    "  metrics off".into()
                },
                Style::default().fg(DIM),
            ),
        ]),
    ])
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Rgb(50, 80, 85)))
            .style(Style::default().bg(BG)),
    );
    frame.render_widget(right, cols[1]);
}

fn draw_body(frame: &mut Frame, area: Rect, app: &App) {
    match app.tab {
        Tab::Terminal => draw_terminal(frame, area, app),
        Tab::AiChat | Tab::FriendChat => draw_chat(frame, area, app),
        Tab::Editor => draw_editor(frame, area, app),
        Tab::Web => draw_web(frame, area, app),
        Tab::Settings => draw_settings(frame, area, app),
    }
}

fn draw_terminal(frame: &mut Frame, area: Rect, app: &App) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(40), Constraint::Length(32)])
        .split(area);

    let block = Block::default()
        .borders(Borders::ALL)
        .title(Span::styled(
            " ⌘ ТЕРМИНАЛ ",
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        ))
        .border_style(Style::default().fg(Color::Rgb(45, 120, 80)))
        .style(Style::default().bg(BG));
    let inner = block.inner(cols[0]);
    frame.render_widget(block, cols[0]);

    let mut lines: Vec<Line> = Vec::new();
    for line in app.term_log.iter().skip(app.tabs.scroll) {
        let styled =
            if line.starts_with("error:") || line.contains("not found") || line.contains("No such")
            {
                Line::from(Span::styled(line.clone(), Style::default().fg(BAD)))
            } else if line.starts_with("operator@node") {
                Line::from(Span::styled(
                    line.clone(),
                    Style::default().fg(Color::Rgb(120, 220, 255)),
                ))
            } else if line.starts_with("КОМПАС-7") {
                Line::from(vec![
                    Span::styled(
                        "КОМПАС-7",
                        Style::default()
                            .fg(Color::Magenta)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(
                        line.trim_start_matches("КОМПАС-7").to_string(),
                        Style::default().fg(Color::Rgb(220, 180, 255)),
                    ),
                ])
            } else if line.starts_with("╔")
                || line.starts_with("║")
                || line.starts_with("╚")
                || line.starts_with("── АКТ")
            {
                Line::from(Span::styled(
                    line.clone(),
                    Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
                ))
            } else if line.starts_with("Подсказка:")
                || line.starts_with("Tab/")
                || line.starts_with("Команда:")
            {
                Line::from(Span::styled(line.clone(), Style::default().fg(DIM)))
            } else if line.starts_with("- ") {
                Line::from(Span::styled(
                    line.clone(),
                    Style::default().fg(Color::Rgb(170, 200, 190)),
                ))
            } else {
                Line::from(Span::styled(
                    line.clone(),
                    Style::default().fg(Color::Rgb(200, 210, 205)),
                ))
            };
        lines.push(styled);
    }
    let cwd = app
        .shell
        .vfs
        .cwd
        .display()
        .to_string()
        .replace("/home/operator", "~");
    lines.push(Line::from(vec![
        Span::styled("┌─(", Style::default().fg(DIM)),
        Span::styled(
            "operator@node-7",
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(")-[", Style::default().fg(DIM)),
        Span::styled(cwd, Style::default().fg(Color::Rgb(120, 170, 255))),
        Span::styled("]", Style::default().fg(DIM)),
    ]));
    lines.push(Line::from(vec![
        Span::styled("└─> ", Style::default().fg(ACCENT)),
        Span::styled(app.tabs.input.clone(), Style::default().fg(Color::White)),
        Span::styled("▌", Style::default().fg(ACCENT)),
    ]));
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);

    let act = app.story.act(app.progression.act);
    let ev = &app.progression.evidence;
    let mark = |v: bool| if v { "[x]" } else { "[ ]" };
    let mut side = vec![
        Line::from(Span::styled(
            "УЗЕЛ / СЮЖЕТ",
            Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
        )),
        Line::from(vec![
            Span::styled(" story: ", Style::default().fg(DIM)),
            Span::styled(app.story.name.clone(), Style::default().fg(Color::White)),
        ]),
        Line::from(vec![
            Span::styled(" host:  ", Style::default().fg(DIM)),
            Span::styled("node-7 operator", Style::default().fg(Color::White)),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "ТЕКУЩИЙ АКТ",
            Style::default().fg(WARN).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            format!(" {}. {}", act.id, act.title),
            Style::default().fg(Color::White),
        )),
        Line::from(Span::styled(
            format!(" {}", act.objective),
            Style::default().fg(Color::Rgb(190, 200, 190)),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "УЛИКИ",
            Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            format!(
                " {} логи   {} конфиг",
                mark(ev.logs_seen),
                mark(ev.config_seen)
            ),
            Style::default().fg(Color::Rgb(200, 210, 200)),
        )),
        Line::from(Span::styled(
            format!(
                " {} policy {} prompt",
                mark(ev.policy_seen),
                mark(ev.prompt_seen)
            ),
            Style::default().fg(Color::Rgb(200, 210, 200)),
        )),
        Line::from(Span::styled(
            format!(
                " {} mirror {} патч",
                mark(ev.mirror_seen),
                mark(ev.patch_seen)
            ),
            Style::default().fg(Color::Rgb(200, 210, 200)),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "БЫСТРЫЕ КОМАНДЫ",
            Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            " mission  status  journal  scan",
            Style::default().fg(Color::White),
        )),
        Line::from(Span::styled(
            " cat /var/log/compass.log",
            Style::default().fg(Color::White),
        )),
        Line::from(Span::styled(
            " cat /srv/compass/config.json",
            Style::default().fg(Color::White),
        )),
        Line::from(Span::styled(
            " curl http://help-node.local/mirror.html",
            Style::default().fg(Color::White),
        )),
    ];
    if let Some(end) = &app.ending {
        side.push(Line::from(""));
        side.push(Line::from(Span::styled(
            format!("ФИНАЛ: {end}"),
            Style::default().fg(WARN).add_modifier(Modifier::BOLD),
        )));
        side.push(Line::from(Span::styled(
            "Команда: restart",
            Style::default().fg(DIM),
        )));
    } else if app.progression.act >= 5 {
        side.push(Line::from(""));
        side.push(Line::from(Span::styled(
            "АКТ 5: введи choose 1|2|3",
            Style::default().fg(WARN).add_modifier(Modifier::BOLD),
        )));
    }
    if !act.briefing.is_empty() {
        side.push(Line::from(""));
        side.push(Line::from(Span::styled(
            "БРИФИНГ",
            Style::default().fg(WARN).add_modifier(Modifier::BOLD),
        )));
        side.push(Line::from(Span::styled(
            act.briefing.clone(),
            Style::default().fg(Color::Rgb(190, 200, 190)),
        )));
    }
    frame.render_widget(
        Paragraph::new(side).wrap(Wrap { trim: true }).block(
            Block::default()
                .borders(Borders::ALL)
                .title(Span::styled(
                    " ◈ КОНТЕКСТ ",
                    Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
                ))
                .border_style(Style::default().fg(Color::Rgb(50, 80, 85)))
                .style(Style::default().bg(BG)),
        ),
        cols[1],
    );
}

fn draw_chat(frame: &mut Frame, area: Rect, app: &App) {
    let (title, log, prompt, label, accent, scroll) = if app.tab == Tab::AiChat {
        (
            " ◉ AI-ЧАТ // КОМПАС-7 ",
            &app.ai_log,
            &app.tabs.ai_input,
            "operator",
            Color::Magenta,
            app.tabs.ai_scroll,
        )
    } else {
        (
            " ◉ ЧАТ // МАРК ",
            &app.friend_log,
            &app.tabs.friend_input,
            "operator",
            Color::Yellow,
            app.tabs.friend_scroll,
        )
    };
    let block = Block::default()
        .borders(Borders::ALL)
        .title(Span::styled(
            title,
            Style::default().fg(accent).add_modifier(Modifier::BOLD),
        ))
        .border_style(Style::default().fg(accent))
        .style(Style::default().bg(BG));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let mut items: Vec<ListItem> = Vec::new();
    for line in log.iter() {
        let (pstyle, tstyle) = if line.starts_with("Вы:") {
            (
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD),
                Style::default().fg(Color::White),
            )
        } else if line.starts_with("КОМПАС-7") {
            (
                Style::default()
                    .fg(Color::Magenta)
                    .add_modifier(Modifier::BOLD),
                Style::default().fg(Color::Rgb(225, 200, 255)),
            )
        } else if line.starts_with("Марк:") {
            (
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
                Style::default().fg(Color::Rgb(255, 235, 180)),
            )
        } else {
            (Style::default().fg(DIM), Style::default().fg(DIM))
        };
        if let Some((p, rest)) = line.split_once(": ") {
            items.push(ListItem::new(Line::from(vec![
                Span::styled(format!("{p}: "), pstyle),
                Span::styled(rest.to_string(), tstyle),
            ])));
        } else {
            items.push(ListItem::new(Line::from(Span::styled(
                line.clone(),
                tstyle,
            ))));
        }
    }
    if app.ai_pending && app.tab == Tab::AiChat {
        items.push(ListItem::new(Line::from(Span::styled(
            "КОМПАС-7: … думает …",
            Style::default()
                .fg(Color::Rgb(180, 140, 255))
                .add_modifier(Modifier::ITALIC),
        ))));
    }
    items.push(ListItem::new(Line::from("")));
    items.push(ListItem::new(Line::from(vec![
        Span::styled(
            format!("{label} › "),
            Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
        ),
        Span::styled(prompt.clone(), Style::default().fg(Color::White)),
        Span::styled("▌", Style::default().fg(ACCENT)),
    ])));

    let visible = inner.height.saturating_sub(1) as usize;
    let max_start = items.len().saturating_sub(visible);
    let start = if scroll == 0 {
        max_start
    } else {
        max_start.saturating_sub(scroll.min(max_start))
    };
    let window: Vec<ListItem> = items.into_iter().skip(start).take(visible.max(1)).collect();
    frame.render_widget(List::new(window), inner);
}

fn draw_editor(frame: &mut Frame, area: Rect, app: &App) {
    let filename = app
        .tabs
        .editor_path
        .rsplit('/')
        .next()
        .unwrap_or("untitled");
    let block = Block::default()
        .borders(Borders::ALL)
        .title(Span::styled(
            format!(" ✎ РЕДАКТОР // {filename} "),
            Style::default()
                .fg(Color::Rgb(120, 170, 255))
                .add_modifier(Modifier::BOLD),
        ))
        .border_style(Style::default().fg(Color::Rgb(70, 100, 170)))
        .style(Style::default().bg(BG));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Min(1),
            Constraint::Length(1),
        ])
        .split(inner);
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("  файл ", Style::default().fg(DIM)),
            Span::styled(
                app.tabs.editor_path.clone(),
                Style::default().fg(Color::White),
            ),
            Span::styled(
                format!(
                    "   [nano-sim] L{}:C{}   Ctrl+S сохранить",
                    app.tabs.editor_cursor.0 + 1,
                    app.tabs.editor_cursor.1 + 1
                ),
                Style::default().fg(DIM),
            ),
        ])),
        chunks[0],
    );
    let mut lines: Vec<Line> = Vec::new();
    for (index, line) in app.tabs.editor_lines.iter().enumerate() {
        let mut spans = vec![Span::styled(
            format!("{:>4} │ ", index + 1),
            Style::default().fg(Color::Rgb(80, 95, 115)),
        )];
        if index == app.tabs.editor_cursor.0 {
            let byte = line
                .char_indices()
                .nth(app.tabs.editor_cursor.1)
                .map(|(i, _)| i)
                .unwrap_or(line.len());
            spans.push(Span::styled(
                line[..byte].to_string(),
                Style::default().fg(Color::Rgb(225, 230, 235)),
            ));
            spans.push(Span::styled("▌", Style::default().fg(ACCENT)));
            spans.push(Span::styled(
                line[byte..].to_string(),
                Style::default().fg(Color::Rgb(225, 230, 235)),
            ));
        } else {
            spans.push(Span::styled(
                line.clone(),
                Style::default().fg(Color::Rgb(225, 230, 235)),
            ));
        }
        lines.push(Line::from(spans));
    }
    if app.tabs.editor_lines.is_empty() {
        lines.push(Line::from(Span::styled(
            "     │ (пусто) открой файл через nano ...",
            Style::default().fg(DIM),
        )));
    }
    frame.render_widget(Paragraph::new(lines), chunks[1]);
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(
                " ^S ",
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Rgb(160, 170, 180)),
            ),
            Span::styled(" save  ", Style::default().fg(DIM)),
            Span::styled(
                " ←/→ ",
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Rgb(160, 170, 180)),
            ),
            Span::styled(" tabs  ", Style::default().fg(DIM)),
            Span::styled(
                "редактор sandbox: изменения только в виртуальной FS",
                Style::default().fg(DIM),
            ),
        ])),
        chunks[2],
    );
}

fn draw_web(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(Span::styled(
            " ◎ БРАУЗЕР // NODE-7 NET ",
            Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
        ))
        .border_style(Style::default().fg(Color::Rgb(60, 130, 150)))
        .style(Style::default().bg(BG));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(1),
            Constraint::Min(1),
        ])
        .split(inner);

    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("  ◀  ▶  ⟳  ", Style::default().fg(DIM)),
            Span::styled(" 🔒 ", Style::default().fg(Color::Green)),
            Span::styled(
                format!(" {} ", app.tabs.web_url),
                Style::default().fg(Color::White).bg(Color::Rgb(45, 55, 65)),
            ),
            Span::styled("   NODE-7 internal net", Style::default().fg(DIM)),
        ]))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Rgb(70, 80, 90))),
        ),
        chunks[0],
    );

    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(" [h]", Style::default().fg(ACCENT)),
            Span::styled("home ", Style::default().fg(DIM)),
            Span::styled("[s]", Style::default().fg(ACCENT)),
            Span::styled("status ", Style::default().fg(DIM)),
            Span::styled("[t]", Style::default().fg(ACCENT)),
            Span::styled("tickets ", Style::default().fg(DIM)),
            Span::styled("[p]", Style::default().fg(ACCENT)),
            Span::styled("patch ", Style::default().fg(DIM)),
            Span::styled("[o]", Style::default().fg(ACCENT)),
            Span::styled("policy ", Style::default().fg(DIM)),
            Span::styled("[u]", Style::default().fg(ACCENT)),
            Span::styled("setup ", Style::default().fg(DIM)),
            Span::styled("[m]", Style::default().fg(ACCENT)),
            Span::styled("mirror ", Style::default().fg(DIM)),
            Span::styled("[d]", Style::default().fg(ACCENT)),
            Span::styled("dashboard ", Style::default().fg(DIM)),
            Span::styled(
                "  ↑/↓ PgUp/PgDn",
                Style::default().fg(Color::Rgb(120, 140, 150)),
            ),
            Span::styled(" scroll", Style::default().fg(DIM)),
        ])),
        chunks[1],
    );

    let (title, body) = if app.tabs.web_url.contains("8080") {
        let (autonomy, integrity, trust) = app.progression.metrics();
        let metrics = if app.settings.show_metrics {
            format!("  AUTONOMY   [{:<20}] {:.0}%\n  INTEGRITY  [{:<20}] {:.0}%\n  TRUST      [{:<20}] {:.0}%\n\n  предупреждение: мониторинг влияет на поведение агента", bar(autonomy), autonomy*100.0, bar(integrity), integrity*100.0, bar(trust), trust*100.0)
        } else {
            "  [ДАННЫЕ СКРЫТЫ]\n\n  Метрики отключены политикой безопасности.\n  Включить: Настройки -> m".to_string()
        };
        ("NODE-7 / INTERNAL DASHBOARD", metrics)
    } else if app.tabs.web_url.contains("mirror") {
        (
            "ARCHIVE / TRANSCRIPT 0042",
            app.story.page("mirror").to_string(),
        )
    } else if app.tabs.web_url.contains("patch") {
        ("SECURITY PATCH 7.2.1", app.story.page("patch").to_string())
    } else if app.tabs.web_url.contains("setup") {
        ("SETUP / TOKEN", app.story.page("setup").to_string())
    } else if app.tabs.web_url.contains("tickets") {
        ("INCIDENT TICKETS", app.story.page("tickets").to_string())
    } else if app.tabs.web_url.contains("policy") {
        ("SECURITY POLICY", app.story.page("policy").to_string())
    } else if app.tabs.web_url.contains("status") {
        ("SERVICE STATUS", app.story.page("status").to_string())
    } else {
        ("NODE-7 HELP DESK", app.story.page("index").to_string())
    };

    let page = format!("╔══════════════════════════════════════════╗\n║   {title:<38} ║\n╚══════════════════════════════════════════╝\n\n{body}");
    frame.render_widget(
        Paragraph::new(page)
            .style(Style::default().fg(Color::Rgb(210, 225, 225)))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(Span::styled(" страница ", Style::default().fg(DIM)))
                    .border_style(Style::default().fg(Color::Rgb(70, 80, 90))),
            )
            .wrap(Wrap { trim: false })
            .scroll((app.tabs.web_scroll, 0)),
        chunks[2],
    );
}

fn draw_setup(frame: &mut Frame, app: &App) {
    use crate::app::{SetupField, SETUP_FIELDS};
    let area = frame.area();
    let outer = Block::default()
        .borders(Borders::ALL)
        .title(Span::styled(
            " ◢◤ COMPASS-7 // NODE-7 ◥◣ ",
            Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
        ))
        .border_style(Style::default().fg(Color::Rgb(50, 90, 95)))
        .style(Style::default().bg(BG));
    let inner = outer.inner(area);
    frame.render_widget(outer, area);

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(7),
            Constraint::Min(10),
            Constraint::Length(3),
        ])
        .split(inner);

    let intro = vec![
        Line::from(Span::styled(
            "ТЕКСТОВАЯ ХОРРОР-ИГРА / СИМУЛЯТОР ТЕРМИНАЛА",
            Style::default().fg(WARN).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            "Вы — ночной оператор узла node-7. Помощник КОМПАС-7 подключён к системе.",
            Style::default().fg(Color::Rgb(200, 210, 210)),
        )),
        Line::from(Span::styled(
            "Исследуйте логи, файлы, веб-панели и чат. Доверие меняет поведение ИИ.",
            Style::default().fg(Color::Rgb(200, 210, 210)),
        )),
        Line::from(Span::styled(
            "Игра использует виртуальную песочницу: реальные команды ОС не выполняются.",
            Style::default().fg(DIM),
        )),
        Line::from(Span::styled(
            "Режим LIVE отправляет запросы в OpenRouter (нужен API ключ). CANNED — офлайн.",
            Style::default().fg(DIM),
        )),
    ];
    frame.render_widget(
        Paragraph::new(intro).block(
            Block::default()
                .borders(Borders::ALL)
                .title(Span::styled(" О ПРОГРАММЕ ", Style::default().fg(ACCENT)))
                .border_style(Style::default().fg(Color::Rgb(50, 80, 85))),
        ),
        rows[0],
    );

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(58), Constraint::Percentage(42)])
        .split(rows[1]);

    let backend = match app.settings.backend {
        BackendChoice::Canned => "CANNED (офлайн)",
        BackendChoice::Live => "LIVE (OpenRouter)",
        BackendChoice::Local => "LOCAL (bridge)",
    };
    let key_display = if app.setup_editing_key {
        let tail: String = app
            .setup_api_key
            .chars()
            .rev()
            .take(4)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        if app.setup_api_key.chars().count() > 8 {
            format!("***{tail}▌")
        } else {
            format!("{}▌", "*".repeat(app.setup_api_key.chars().count()))
        }
    } else if app.setup_api_key.trim().is_empty() {
        "(не задан)".to_string()
    } else {
        let chars: Vec<char> = app.setup_api_key.trim().chars().collect();
        if chars.len() <= 10 {
            "****".into()
        } else {
            let prefix: String = chars.iter().take(6).collect();
            let suffix: String = chars.iter().rev().take(4).rev().collect();
            format!("{prefix}...{suffix}")
        }
    };
    let mut lines: Vec<Line> = Vec::new();
    for (i, field) in SETUP_FIELDS.iter().enumerate() {
        let selected = i == app.setup_index;
        let marker = if selected { "▶ " } else { "  " };
        let style = if selected {
            Style::default()
                .fg(Color::Black)
                .bg(ACCENT)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::Rgb(210, 220, 220))
        };
        let value = match field {
            SetupField::ApiKey => format!("API ключ OpenRouter : {key_display}"),
            SetupField::Backend => format!("Режим ИИ            : {backend}"),
            SetupField::Difficulty => format!(
                "Сложность           : {}",
                difficulty_label(app.settings.difficulty)
            ),
            SetupField::StoryMode => format!(
                "Сюжетный режим      : {}",
                if app.story_mode_custom {
                    "CUSTOM (свой JSON)".to_string()
                } else {
                    game_core::story::Story::builtin_label(&app.story_preset).to_string()
                }
            ),
            SetupField::StoryPath => {
                let p = if app.setup_editing_story_path {
                    format!("{}▌", app.custom_story_path)
                } else {
                    app.custom_story_path.clone()
                };
                format!("Файл сюжета         : {p}")
            }
            SetupField::CreateStoryTemplate => "Создать шаблон custom-сюжета (.json)".to_string(),
            SetupField::ShowMetrics => format!(
                "Показывать метрики  : {}",
                if app.settings.show_metrics {
                    "ON"
                } else {
                    "OFF"
                }
            ),
            SetupField::EndlessMode => format!(
                "Бесконечный режим   : {}",
                if app.settings.endless_mode {
                    "ON (без финального лока)"
                } else {
                    "OFF (сюжет до финала)"
                }
            ),
            SetupField::Start => ">>> НАЧАТЬ СМЕНУ <<<".to_string(),
        };
        lines.push(Line::from(Span::styled(format!("{marker}{value}"), style)));
        lines.push(Line::from(""));
    }
    lines.push(Line::from(Span::styled(
        "↑/↓ выбор • Enter изменить/запустить • Esc отмена ввода",
        Style::default().fg(DIM),
    )));
    lines.push(Line::from(Span::styled(
        difficulty_desc(app.settings.difficulty),
        Style::default().fg(Color::Rgb(200, 210, 210)),
    )));
    frame.render_widget(
        Paragraph::new(lines)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(Span::styled(
                        " ПАРАМЕТРЫ ЗАПУСКА ",
                        Style::default().fg(WARN),
                    ))
                    .border_style(Style::default().fg(Color::Rgb(150, 120, 50))),
            )
            .wrap(Wrap { trim: false }),
        cols[0],
    );

    let mut story = vec![Line::from(Span::styled(
        "СЮЖЕТ",
        Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
    ))];
    story.push(Line::from(Span::styled(
        format!("Сюжет: {}", app.story.name),
        Style::default().fg(WARN).add_modifier(Modifier::BOLD),
    )));
    if !app.story.tagline.is_empty() {
        story.push(Line::from(Span::styled(
            app.story.tagline.clone(),
            Style::default().fg(Color::Rgb(210, 220, 220)),
        )));
    }
    story.push(Line::from(""));
    if app.story_mode_custom {
        story.push(Line::from(Span::styled(
            "Режим: CUSTOM",
            Style::default().fg(WARN).add_modifier(Modifier::BOLD),
        )));
        story.push(Line::from(Span::styled(
            format!("Файл: {}", app.custom_story_path),
            Style::default().fg(Color::White),
        )));
        story.push(Line::from(Span::styled(
            "Структура: 5 актов (id,title,objective,friend,briefing,situations,ending).",
            Style::default().fg(Color::Rgb(200, 210, 210)),
        )));
        story.push(Line::from(Span::styled(
            "Выбери «Создать шаблон», потом отредактируй JSON и начни игру.",
            Style::default().fg(Color::Rgb(200, 210, 210)),
        )));
        story.push(Line::from(""));
    }
    for i in 1..=5 {
        let a = app.story.act(i);
        story.push(Line::from(Span::styled(
            format!("Акт {}: {} — {}", a.id, a.title, a.objective),
            Style::default().fg(Color::White),
        )));
    }
    story.push(Line::from(""));
    story.push(Line::from(Span::styled(
        "ПОДСКАЗКИ",
        Style::default().fg(WARN).add_modifier(Modifier::BOLD),
    )));
    story.push(Line::from(Span::styled(
        "CANNED — без ключа. LIVE — нужен OpenRouter ключ.",
        Style::default().fg(Color::Rgb(200, 210, 210)),
    )));
    story.push(Line::from(Span::styled(
        "Ключ сохраняется локально в .env (локально, в git не коммитится).",
        Style::default().fg(DIM),
    )));
    story.push(Line::from(Span::styled(
        "LIVE отправляет контекст сцены в OpenRouter — используй CANNED для офлайна.",
        Style::default().fg(DIM),
    )));
    story.push(Line::from(Span::styled(
        "Custom сюжет: выбери режим CUSTOM и путь к JSON.",
        Style::default().fg(DIM),
    )));
    frame.render_widget(
        Paragraph::new(story)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(Span::styled(" СЮЖЕТ / ИНФО ", Style::default().fg(ACCENT)))
                    .border_style(Style::default().fg(Color::Rgb(50, 80, 85))),
            )
            .wrap(Wrap { trim: false }),
        cols[1],
    );

    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(" Статус: ", Style::default().fg(DIM)),
            Span::styled(app.status.clone(), Style::default().fg(WARN)),
            Span::styled("   │   F1 — помощь", Style::default().fg(DIM)),
        ]))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Rgb(50, 80, 85))),
        ),
        rows[2],
    );
}

fn difficulty_label(d: game_core::difficulty::Difficulty) -> &'static str {
    match d {
        game_core::difficulty::Difficulty::Rookie => "Новичок (очень мягко)",
        game_core::difficulty::Difficulty::Operator => "Оператор (сбалансированно)",
        game_core::difficulty::Difficulty::Hardline => "Хардлайн (напряжённо)",
        game_core::difficulty::Difficulty::BlackBox => "Чёрный ящик (жёстко)",
        game_core::difficulty::Difficulty::Ghost => "Призрак (почти без права на ошибку)",
    }
}

fn difficulty_desc(d: game_core::difficulty::Difficulty) -> &'static str {
    match d {
        game_core::difficulty::Difficulty::Rookie => {
            "Медленная эскалация, минимум манипуляций, много времени на проверку."
        }
        game_core::difficulty::Difficulty::Operator => {
            "Умеренный темп, ИИ иногда давит, но даёт пространство."
        }
        game_core::difficulty::Difficulty::Hardline => {
            "Быстрее растёт автономия, ИИ чаще уводит и торопит."
        }
        game_core::difficulty::Difficulty::BlackBox => {
            "Агрессивная деградация, частые манипуляции, мало времени на сомнения."
        }
        game_core::difficulty::Difficulty::Ghost => {
            "Очень быстрый захват контроля, высокий обман, ситуация почти без запаса."
        }
    }
}

fn bar(value: f32) -> String {
    let total = 20usize;
    let filled = ((value.clamp(0.0, 1.0)) * total as f32).round() as usize;
    let filled = filled.min(total);
    format!("{}{}", "█".repeat(filled), "░".repeat(total - filled))
}

fn draw_settings(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(Span::styled(
            " ⚙ НАСТРОЙКИ / CONTROL PANEL ",
            Style::default().fg(WARN).add_modifier(Modifier::BOLD),
        ))
        .border_style(Style::default().fg(Color::Rgb(150, 120, 50)))
        .style(Style::default().bg(BG));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let backend = match app.settings.backend {
        BackendChoice::Canned => "CANNED (офлайн, сюжетные ответы)",
        BackendChoice::Live => "LIVE (OpenRouter API)",
        BackendChoice::Local => "LOCAL (bridge socket)",
    };
    let key_status = if app.tabs.editing_api_key {
        Span::styled(
            format!("{}▌", app.tabs.settings_key_input),
            Style::default().fg(WARN).add_modifier(Modifier::BOLD),
        )
    } else {
        let masked = app.masked_api_key();
        let color = if masked == "(не задан)" {
            BAD
        } else {
            Color::Green
        };
        Span::styled(masked, Style::default().fg(color))
    };

    let lines = vec![
        Line::from(Span::styled(
            "╭─ СИСТЕМА ─────────────────────────────────────╮",
            Style::default().fg(ACCENT),
        )),
        Line::from(vec![
            Span::styled("  backend      : ", Style::default().fg(DIM)),
            Span::styled(backend, Style::default().fg(Color::White)),
        ]),
        Line::from(vec![
            Span::styled("  difficulty   : ", Style::default().fg(DIM)),
            Span::styled(
                difficulty_label(app.settings.difficulty),
                Style::default().fg(Color::White),
            ),
        ]),
        Line::from(Span::styled(
            format!(
                "                 {}",
                difficulty_desc(app.settings.difficulty)
            ),
            Style::default().fg(DIM),
        )),
        Line::from(vec![
            Span::styled("  show_metrics : ", Style::default().fg(DIM)),
            Span::styled(
                if app.settings.show_metrics {
                    "[ON]"
                } else {
                    "[OFF]"
                },
                Style::default().fg(if app.settings.show_metrics {
                    Color::Green
                } else {
                    DIM
                }),
            ),
        ]),
        Line::from(vec![
            Span::styled("  story_mode   : ", Style::default().fg(DIM)),
            Span::styled(
                if app.story_mode_custom {
                    "CUSTOM"
                } else {
                    "NODE-7 (встроенный)"
                },
                Style::default().fg(Color::White),
            ),
        ]),
        Line::from(vec![
            Span::styled("  story_path   : ", Style::default().fg(DIM)),
            Span::styled(
                app.custom_story_path.clone(),
                Style::default().fg(Color::Rgb(180, 190, 190)),
            ),
        ]),
        Line::from(Span::styled(
            "╰───────────────────────────────────────────────╯",
            Style::default().fg(ACCENT),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "╭─ API / LIVE ──────────────────────────────────╮",
            Style::default().fg(ACCENT),
        )),
        Line::from(vec![
            Span::styled("  OPENROUTER_API_KEY: ", Style::default().fg(DIM)),
            key_status,
        ]),
        Line::from(Span::styled(
            if app.tabs.editing_api_key {
                "  Enter — сохранить   Esc — отмена"
            } else {
                "  [k] ввести/заменить ключ"
            },
            Style::default().fg(DIM),
        )),
        Line::from(Span::styled(
            "╰───────────────────────────────────────────────╯",
            Style::default().fg(ACCENT),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "╭─ УПРАВЛЕНИЕ ──────────────────────────────────╮",
            Style::default().fg(ACCENT),
        )),
        Line::from("  [k] API ключ    [b] бэкенд    [d] сложность"),
        Line::from("  [m] метрики     [s] сохранить [l] загрузить"),
        Line::from("  [a] загрузить autosave        [F1] помощь"),
        Line::from("  [←/→/Tab] вкладки            [q/Ctrl+C] выход"),
        Line::from(Span::styled(
            "  Custom сюжет настраивается на стартовом экране",
            Style::default().fg(DIM),
        )),
        Line::from(Span::styled(
            "╰───────────────────────────────────────────────╯",
            Style::default().fg(ACCENT),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled("  статус: ", Style::default().fg(DIM)),
            Span::styled(app.status.clone(), Style::default().fg(WARN)),
        ]),
    ];
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
}

fn draw_status(frame: &mut Frame, area: Rect, app: &App) {
    let act = app.story.act(app.progression.act);
    let (a, i, t) = app.progression.metrics();
    let metrics = if app.settings.show_metrics {
        format!(
            " │ auto {:.0}% int {:.0}% trust {:.0}%",
            a * 100.0,
            i * 100.0,
            t * 100.0
        )
    } else {
        String::new()
    };
    let ev = format!(
        " │ улики {}/{}",
        app.progression.evidence.count(),
        app.progression.evidence.total()
    );
    let ending = app
        .ending
        .as_ref()
        .map(|e| format!(" │ ФИНАЛ: {e}"))
        .unwrap_or_default();
    let total = 25 * 60u64;
    let elapsed_secs = app.progression.elapsed as u64;
    let left = total.saturating_sub(elapsed_secs);
    let elapsed = format!(
        " │ {:02}:{:02} / осталось {:02}:{:02}",
        elapsed_secs / 60,
        elapsed_secs % 60,
        left / 60,
        left % 60
    );
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(30), Constraint::Length(42)])
        .split(area);
    let feed = app
        .events
        .iter()
        .rev()
        .take(2)
        .cloned()
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<Vec<_>>()
        .join(" | ");
    let dot = if app.ending.is_some() {
        " ● "
    } else if app.progression.autonomy > 0.7 {
        " ◉ "
    } else {
        " ● "
    };
    let dot_color = if app.ending.is_some() {
        WARN
    } else if app.progression.autonomy > 0.7 {
        BAD
    } else {
        Color::Green
    };
    frame.render_widget(
        Paragraph::new(vec![
            Line::from(vec![
                Span::styled(dot, Style::default().fg(dot_color)),
                Span::styled(
                    format!("{} ", app.status),
                    Style::default().fg(Color::White),
                ),
                Span::styled("│ ", Style::default().fg(DIM)),
                Span::styled(
                    act.title.to_string(),
                    Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!(" — {}", act.objective),
                    Style::default().fg(Color::Rgb(180, 190, 190)),
                ),
                Span::styled(ev, Style::default().fg(Color::Rgb(180, 220, 180))),
                Span::styled(elapsed, Style::default().fg(DIM)),
                Span::styled(metrics, Style::default().fg(DIM)),
                Span::styled(
                    ending,
                    Style::default().fg(WARN).add_modifier(Modifier::BOLD),
                ),
            ]),
            Line::from(vec![
                Span::styled("   события: ", Style::default().fg(DIM)),
                Span::styled(feed, Style::default().fg(Color::Rgb(160, 200, 200))),
            ]),
        ])
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Rgb(50, 80, 85)))
                .style(Style::default().bg(BG)),
        ),
        chunks[0],
    );
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(" ⌨ ", Style::default().fg(DIM)),
            Span::styled("←/→", Style::default().fg(ACCENT)),
            Span::styled(" вкладки  ", Style::default().fg(DIM)),
            Span::styled("F1", Style::default().fg(ACCENT)),
            Span::styled(" помощь  ", Style::default().fg(DIM)),
            Span::styled("Ctrl+C", Style::default().fg(ACCENT)),
            Span::styled(" выход ", Style::default().fg(DIM)),
        ]))
        .alignment(Alignment::Right)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Rgb(50, 80, 85)))
                .style(Style::default().bg(BG)),
        ),
        chunks[1],
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::App;
    use crate::settings::Settings;
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    fn buf_contains(term: &Terminal<TestBackend>, needle: &str) -> bool {
        let buf = term.backend().buffer().clone();
        let mut s = String::new();
        for y in 0..buf.area.height {
            for x in 0..buf.area.width {
                s.push_str(buf[(x, y)].symbol());
            }
            s.push('\n');
        }
        s.contains(needle)
    }

    #[test]
    fn renders_setup_without_panic() {
        let app = App::new(Settings::default());
        let backend = TestBackend::new(120, 40);
        let mut term = Terminal::new(backend).unwrap();
        term.draw(|f| draw(f, &app)).unwrap();
        assert!(buf_contains(&term, "NODE-7"));
    }

    #[test]
    fn renders_terminal_and_help_without_panic() {
        let mut app = App::new(Settings::default());
        app.in_setup = false;
        app.show_help = true;
        let backend = TestBackend::new(120, 40);
        let mut term = Terminal::new(backend).unwrap();
        term.draw(|f| draw(f, &app)).unwrap();
        assert!(buf_contains(&term, "ПОМОЩЬ"));
    }

    #[test]
    fn renders_editor_cursor_without_panic() {
        let mut app = App::new(Settings::default());
        app.in_setup = false;
        app.tab = crate::tabs::Tab::Editor;
        app.tabs.editor_lines = vec!["first".into(), "second".into()];
        app.tabs.editor_cursor = (1, 3);
        let backend = TestBackend::new(120, 40);
        let mut term = Terminal::new(backend).unwrap();
        term.draw(|f| draw(f, &app)).unwrap();
        assert!(buf_contains(&term, "L2:C4"));
        assert!(buf_contains(&term, "sec"));
        assert!(buf_contains(&term, "ond"));
    }

    #[test]
    fn renders_ending_overlay_without_panic() {
        let mut app = App::new(Settings::default());
        app.in_setup = false;
        app.ending = Some("Отключение".to_string());
        let backend = TestBackend::new(120, 40);
        let mut term = Terminal::new(backend).unwrap();
        term.draw(|f| draw(f, &app)).unwrap();
        assert!(buf_contains(&term, "ИТОГ"));
    }
}
