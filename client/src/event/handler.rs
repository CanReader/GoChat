use crossterm::event::{self, Event, KeyCode, KeyModifiers};
use tokio::sync::mpsc;

use crate::action::Action;
use crate::state::{InputMode, LoginField, Screen};

pub async fn handle_events(
    action_tx: mpsc::UnboundedSender<Action>,
    screen: Screen,
    _input_mode: InputMode,
    login_field: LoginField,
) {
    if event::poll(std::time::Duration::from_millis(50)).unwrap_or(false) {
        if let Ok(Event::Key(key)) = event::read() {
            let action = match screen {
                Screen::Login => handle_login_key(key.code, key.modifiers, login_field),
                Screen::Chat => handle_chat_key(key.code, key.modifiers),
            };
            if let Some(action) = action {
                let _ = action_tx.send(action);
            }
        }
    }
}

fn handle_login_key(
    code: KeyCode,
    modifiers: KeyModifiers,
    field: LoginField,
) -> Option<Action> {
    if modifiers.contains(KeyModifiers::CONTROL) && code == KeyCode::Char('c') {
        return Some(Action::Quit);
    }

    match code {
        KeyCode::Tab => {
            // Toggle between username/password handled in app
            None // We'll handle this directly in the app
        }
        KeyCode::Enter => Some(Action::Login(String::new(), String::new())), // Placeholder, app fills in
        KeyCode::F(1) => Some(Action::Register(String::new(), String::new())), // Toggle register mode
        _ => None, // Character input handled directly in app
    }
}

fn handle_chat_key(code: KeyCode, modifiers: KeyModifiers) -> Option<Action> {
    if modifiers.contains(KeyModifiers::CONTROL) {
        return match code {
            KeyCode::Char('c') | KeyCode::Char('q') => Some(Action::Quit),
            KeyCode::Char('m') => Some(Action::ToggleMembers),
            KeyCode::Char('n') => Some(Action::CreateRoom(String::new())),
            KeyCode::Char('r') => Some(Action::RefreshRooms),
            _ => None,
        };
    }

    match code {
        KeyCode::Enter => Some(Action::SendMessage(String::new())), // App fills in actual message
        KeyCode::Up if modifiers.contains(KeyModifiers::ALT) => Some(Action::PrevRoom),
        KeyCode::Down if modifiers.contains(KeyModifiers::ALT) => Some(Action::NextRoom),
        KeyCode::PageUp => Some(Action::ScrollUp),
        KeyCode::PageDown => Some(Action::ScrollDown),
        _ => None,
    }
}
