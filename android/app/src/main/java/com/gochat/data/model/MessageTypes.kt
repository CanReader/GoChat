package com.gochat.data.model

object MessageTypes {
    const val CHAT_SEND = "chat.send"
    const val CHAT_MESSAGE = "chat.message"
    const val CHAT_EDIT = "chat.edit"
    const val CHAT_EDITED = "chat.edited"
    const val CHAT_HISTORY = "chat.history"
    const val CHAT_HISTORY_RESPONSE = "chat.history.response"

    const val ROOM_CREATE = "room.create"
    const val ROOM_CREATED = "room.created"
    const val ROOM_JOIN = "room.join"
    const val ROOM_JOINED = "room.joined"
    const val ROOM_LEAVE = "room.leave"
    const val ROOM_LEFT = "room.left"
    const val ROOM_LIST = "room.list"
    const val ROOM_LIST_RESPONSE = "room.list.response"
    const val ROOM_MEMBERS = "room.members"
    const val ROOM_MEMBERS_RESPONSE = "room.members.response"

    const val PRESENCE_ONLINE = "presence.online"
    const val PRESENCE_OFFLINE = "presence.offline"
    const val PRESENCE_TYPING = "presence.typing"

    const val SYSTEM_PING = "system.ping"
    const val SYSTEM_PONG = "system.pong"
    const val SYSTEM_ERROR = "system.error"
}
