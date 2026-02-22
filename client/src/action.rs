use crate::protocol::*;

#[derive(Debug, Clone)]
pub enum Action {
    // UI actions
    Quit,
    Tick,
    ToggleMembers,
    NextRoom,
    PrevRoom,
    ScrollUp,
    ScrollDown,

    // Auth actions
    Login(String, String),     // username, password
    Register(String, String),  // username, password

    // Chat actions
    SendMessage(String),
    EditMessage(String, String), // message_id, content
    RequestHistory,

    // Room actions
    CreateRoom(String),
    JoinRoom(String),   // room_id
    LeaveRoom(String),  // room_id
    SelectRoom(String), // room_id
    RefreshRooms,
    RequestMembers,

    // Typing
    StartTyping,
    StopTyping,

    // Events from server
    Connected,
    Disconnected,
    AuthSuccess(AuthResponse),
    AuthError(String),
    WsMessage(Envelope),
    Error(String),
}
