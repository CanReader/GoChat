use std::collections::HashMap;

use crate::protocol::{ChatMessage, MemberInfo, RoomInfo};

#[derive(Debug, Clone, PartialEq)]
pub enum Screen {
    Login,
    Chat,
}

#[derive(Debug, Clone, PartialEq)]
pub enum InputMode {
    Normal,
    Editing,
}

#[derive(Debug, Clone, PartialEq)]
pub enum LoginField {
    Username,
    Password,
}

pub struct AppState {
    pub screen: Screen,
    pub input_mode: InputMode,
    pub connected: bool,
    pub status_message: String,

    // Auth
    pub login_field: LoginField,
    pub login_username: String,
    pub login_password: String,
    pub is_registering: bool,
    pub auth_token: Option<String>,
    pub user_id: Option<String>,
    pub username: Option<String>,

    // Rooms
    pub rooms: Vec<RoomInfo>,
    pub selected_room_idx: usize,
    pub current_room_id: Option<String>,

    // Messages per room
    pub messages: HashMap<String, Vec<ChatMessage>>,
    pub message_scroll: usize,

    // Members
    pub members: HashMap<String, Vec<MemberInfo>>,
    pub show_members: bool,

    // Input
    pub input: String,
    pub cursor_pos: usize,

    // Typing indicators
    pub typing_users: HashMap<String, Vec<String>>, // room_id -> [usernames]
    pub is_typing: bool,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            screen: Screen::Login,
            input_mode: InputMode::Editing,
            connected: false,
            status_message: "Welcome to GoChat".to_string(),

            login_field: LoginField::Username,
            login_username: String::new(),
            login_password: String::new(),
            is_registering: false,
            auth_token: None,
            user_id: None,
            username: None,

            rooms: Vec::new(),
            selected_room_idx: 0,
            current_room_id: None,

            messages: HashMap::new(),
            message_scroll: 0,

            members: HashMap::new(),
            show_members: false,

            input: String::new(),
            cursor_pos: 0,

            typing_users: HashMap::new(),
            is_typing: false,
        }
    }

    pub fn current_room(&self) -> Option<&RoomInfo> {
        self.current_room_id.as_ref().and_then(|id| {
            self.rooms.iter().find(|r| r.id == *id)
        })
    }

    pub fn current_messages(&self) -> &[ChatMessage] {
        self.current_room_id
            .as_ref()
            .and_then(|id| self.messages.get(id))
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }

    pub fn current_members(&self) -> &[MemberInfo] {
        self.current_room_id
            .as_ref()
            .and_then(|id| self.members.get(id))
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }

    pub fn current_typing(&self) -> &[String] {
        self.current_room_id
            .as_ref()
            .and_then(|id| self.typing_users.get(id))
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }
}
