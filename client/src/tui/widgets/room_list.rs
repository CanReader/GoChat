use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem},
    Frame,
};

use crate::state::AppState;

pub fn render(f: &mut Frame, area: Rect, state: &AppState) {
    let items: Vec<ListItem> = state
        .rooms
        .iter()
        .enumerate()
        .map(|(i, room)| {
            let is_selected = state.current_room_id.as_deref() == Some(&room.id);
            let is_highlighted = i == state.selected_room_idx;

            let prefix = if is_selected { "▶ " } else { "  " };

            let unread_indicator = if state
                .typing_users
                .get(&room.id)
                .map_or(false, |t| !t.is_empty())
            {
                " ✎"
            } else {
                ""
            };

            let style = if is_highlighted {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else if is_selected {
                Style::default().fg(Color::Cyan)
            } else {
                Style::default().fg(Color::White)
            };

            ListItem::new(Line::from(vec![
                Span::styled(prefix, style),
                Span::styled(format!("#{}", room.name), style),
                Span::styled(unread_indicator, Style::default().fg(Color::Green)),
            ]))
        })
        .collect();

    let block = Block::default()
        .title(" Rooms ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(80, 80, 100)));

    let list = List::new(items).block(block);
    f.render_widget(list, area);
}
