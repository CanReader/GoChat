use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem},
    Frame,
};

use crate::state::AppState;

pub fn render(f: &mut Frame, area: Rect, state: &AppState) {
    let members = state.current_members();

    let items: Vec<ListItem> = members
        .iter()
        .map(|m| {
            let indicator = if m.online {
                Span::styled("● ", Style::default().fg(Color::Green))
            } else {
                Span::styled("○ ", Style::default().fg(Color::DarkGray))
            };

            let name_style = if m.online {
                Style::default().fg(Color::White)
            } else {
                Style::default().fg(Color::DarkGray)
            };

            let is_self = state.user_id.as_deref() == Some(&m.user_id);
            let suffix = if is_self {
                Span::styled(
                    " (you)",
                    Style::default()
                        .fg(Color::DarkGray)
                        .add_modifier(Modifier::ITALIC),
                )
            } else {
                Span::raw("")
            };

            ListItem::new(Line::from(vec![
                indicator,
                Span::styled(&m.username, name_style),
                suffix,
            ]))
        })
        .collect();

    let block = Block::default()
        .title(" Members ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(80, 80, 100)));

    let list = List::new(items).block(block);
    f.render_widget(list, area);
}
