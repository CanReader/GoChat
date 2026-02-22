use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};

use crate::state::AppState;

pub fn render(f: &mut Frame, area: Rect, state: &AppState) {
    let messages = state.current_messages();

    let mut lines: Vec<Line> = Vec::new();

    if messages.is_empty() {
        lines.push(Line::from(Span::styled(
            "  No messages yet. Start the conversation!",
            Style::default().fg(Color::DarkGray),
        )));
    } else {
        for msg in messages.iter() {
            let time = msg.created_at.format("%H:%M");
            let is_own = state.user_id.as_deref() == Some(&msg.user_id);

            let edited = if msg.edited_at.is_some() {
                " (edited)"
            } else {
                ""
            };

            let username_color = if is_own { Color::Green } else { Color::Cyan };

            lines.push(Line::from(vec![
                Span::styled(
                    format!("[{}] ", time),
                    Style::default().fg(Color::DarkGray),
                ),
                Span::styled(
                    format!("{}", msg.username),
                    Style::default()
                        .fg(username_color)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(edited, Style::default().fg(Color::DarkGray)),
                Span::styled(format!(": {}", msg.content), Style::default().fg(Color::White)),
            ]));
        }
    }

    let title = if let Some(room) = state.current_room() {
        format!(" #{} ", room.name)
    } else {
        " Messages ".to_string()
    };

    // Auto-scroll to bottom
    let visible_height = area.height.saturating_sub(2) as usize;
    let scroll = if lines.len() > visible_height {
        (lines.len() - visible_height).saturating_sub(state.message_scroll)
    } else {
        0
    };

    let messages_widget = Paragraph::new(lines)
        .block(
            Block::default()
                .title(title)
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Rgb(80, 80, 100))),
        )
        .wrap(Wrap { trim: false })
        .scroll((scroll as u16, 0));

    f.render_widget(messages_widget, area);
}
