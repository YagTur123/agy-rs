use crate::app::{App, Mode};
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, List, ListItem, Paragraph, Wrap};
use ratatui::Frame;

pub fn draw(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(8),
            Constraint::Length(3),
        ])
        .split(f.area());

    let model_label = app
        .active_model()
        .map(|m| format!("{} ({}%)", m.label, m.quota_percent()))
        .unwrap_or_else(|| "None".to_string());

    let header = Paragraph::new(Line::from(vec![
        Span::styled(
            " agy-rs ",
            Style::default()
                .fg(Color::Black)
                .bg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(format!("  Model: {}  |  {}  |  ", model_label, app.status)),
        Span::styled(
            "[Ctrl+M] Models  [Ctrl+N] New  [Ctrl+R] Refresh  [Ctrl+C] Quit",
            Style::default().fg(Color::DarkGray),
        ),
    ]))
    .block(Block::default().borders(Borders::ALL));
    f.render_widget(header, chunks[0]);

    let body = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(28), Constraint::Min(30)])
        .split(chunks[1]);

    let traj_items: Vec<ListItem> = if app.trajectories.is_empty() {
        vec![ListItem::new(" (no conversations)")]
    } else {
        app.trajectories
            .iter()
            .map(|(id, t)| {
                let title = if t.summary.is_empty() {
                    id.chars().take(18).collect::<String>()
                } else {
                    t.summary.chars().take(24).collect::<String>()
                };
                let active = app.active_cascade_id.as_deref() == Some(id.as_str());
                let style = if active {
                    Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)
                } else {
                    Style::default()
                };
                ListItem::new(format!(" {}", title)).style(style)
            })
            .collect()
    };
    let sidebar = List::new(traj_items)
        .block(Block::default().title(" Conversations ").borders(Borders::ALL));
    f.render_widget(sidebar, body[0]);

    let mut chat_lines: Vec<Line> = Vec::new();
    if app.messages.is_empty() {
        chat_lines.push(Line::from(Span::styled(
            "Type a prompt below and press Enter. Press Ctrl+M to pick an Orchestrator or model.",
            Style::default().fg(Color::DarkGray),
        )));
    } else {
        for msg in &app.messages {
            let (tag, color) = if msg.role == "user" {
                ("YOU", Color::Green)
            } else {
                ("AGY", Color::Cyan)
            };
            chat_lines.push(Line::from(Span::styled(
                format!("[{}]", tag),
                Style::default().fg(color).add_modifier(Modifier::BOLD),
            )));
            for line in msg.text.lines() {
                chat_lines.push(Line::from(line.to_string()));
            }
            chat_lines.push(Line::from(""));
        }
    }

    let chat = Paragraph::new(chat_lines)
        .wrap(Wrap { trim: false })
        .scroll((app.scroll, 0))
        .block(Block::default().title(" Chat ").borders(Borders::ALL));
    f.render_widget(chat, body[1]);

    let input = Paragraph::new(app.input.as_str())
        .block(Block::default().title(" Prompt (Enter to send) ").borders(Borders::ALL));
    f.render_widget(input, chunks[2]);

    if app.mode == Mode::ModelPicker {
        draw_model_picker(f, app);
    }
}

fn draw_model_picker(f: &mut Frame, app: &App) {
    let area = centered_rect(70, 70, f.area());
    f.render_widget(Clear, area);
    let items: Vec<ListItem> = app
        .models
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let kind = if m.is_orchestrator() { "[ORCH] " } else { "       " };
            let line = format!(" {}{:<28} {:>3}%", kind, m.label, m.quota_percent());
            let style = if i == app.picker_idx {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Cyan)
                    .add_modifier(Modifier::BOLD)
            } else if m.is_orchestrator() {
                Style::default().fg(Color::Yellow)
            } else {
                Style::default()
            };
            ListItem::new(line).style(style)
        })
        .collect();
    let list = List::new(items).block(
        Block::default()
            .title(" Select Model / Orchestrator (Up/Down, Enter, Esc) ")
            .borders(Borders::ALL),
    );
    f.render_widget(list, area);
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let vert = Layout::default()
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
        .split(vert[1])[1]
}
