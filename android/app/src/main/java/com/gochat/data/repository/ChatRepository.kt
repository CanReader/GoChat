package com.gochat.data.repository

import com.gochat.data.model.*
import com.gochat.data.remote.ChatWebSocket
import com.google.gson.Gson
import kotlinx.coroutines.*
import kotlinx.coroutines.flow.*

class ChatRepository(
    private val webSocket: ChatWebSocket,
    private val gson: Gson
) {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Default)

    private val _rooms = MutableStateFlow<List<RoomInfo>>(emptyList())
    val rooms: StateFlow<List<RoomInfo>> = _rooms

    private val _messages = MutableStateFlow<Map<String, List<ChatMessage>>>(emptyMap())
    val messages: StateFlow<Map<String, List<ChatMessage>>> = _messages

    private val _members = MutableStateFlow<Map<String, List<MemberInfo>>>(emptyMap())
    val members: StateFlow<Map<String, List<MemberInfo>>> = _members

    private val _typingUsers = MutableStateFlow<Map<String, Set<String>>>(emptyMap())
    val typingUsers: StateFlow<Map<String, Set<String>>> = _typingUsers

    private val _errors = MutableSharedFlow<SystemError>(extraBufferCapacity = 16)
    val errors: SharedFlow<SystemError> = _errors

    val connected: StateFlow<Boolean> = webSocket.connected

    private val typingTimers = mutableMapOf<String, Job>()

    init {
        scope.launch {
            webSocket.messages.collect { envelope ->
                handleMessage(envelope)
            }
        }
    }

    private fun handleMessage(envelope: Envelope) {
        when (envelope.type) {
            MessageTypes.CHAT_MESSAGE, MessageTypes.CHAT_EDITED -> {
                val msg = gson.fromJson(envelope.payload, ChatMessage::class.java)
                _messages.update { map ->
                    val roomMessages = map[msg.roomId].orEmpty().toMutableList()
                    if (envelope.type == MessageTypes.CHAT_EDITED) {
                        val idx = roomMessages.indexOfFirst { it.id == msg.id }
                        if (idx >= 0) roomMessages[idx] = msg
                        else roomMessages.add(msg)
                    } else {
                        roomMessages.add(msg)
                    }
                    map + (msg.roomId to roomMessages)
                }
            }

            MessageTypes.CHAT_HISTORY_RESPONSE -> {
                val response = gson.fromJson(envelope.payload, ChatHistoryResponse::class.java)
                _messages.update { map ->
                    val existing = map[response.roomId].orEmpty()
                    val existingIds = existing.map { it.id }.toSet()
                    val newMsgs = response.messages.filter { it.id !in existingIds }
                    map + (response.roomId to (newMsgs + existing).sortedBy { it.createdAt })
                }
            }

            MessageTypes.ROOM_LIST_RESPONSE -> {
                val response = gson.fromJson(envelope.payload, RoomListResponse::class.java)
                _rooms.value = response.rooms
            }

            MessageTypes.ROOM_CREATED, MessageTypes.ROOM_JOINED -> {
                val room = gson.fromJson(envelope.payload, RoomInfo::class.java)
                _rooms.update { list ->
                    if (list.any { it.id == room.id }) list else list + room
                }
            }

            MessageTypes.ROOM_LEFT -> {
                val payload = gson.fromJson(envelope.payload, RoomLeave::class.java)
                _rooms.update { list -> list.filter { it.id != payload.roomId } }
                _messages.update { it - payload.roomId }
                _members.update { it - payload.roomId }
            }

            MessageTypes.ROOM_MEMBERS_RESPONSE -> {
                val response = gson.fromJson(envelope.payload, RoomMembersResponse::class.java)
                _members.update { it + (response.roomId to response.members) }
            }

            MessageTypes.PRESENCE_ONLINE, MessageTypes.PRESENCE_OFFLINE -> {
                val update = gson.fromJson(envelope.payload, PresenceUpdate::class.java)
                _members.update { map ->
                    val roomMembers = map[update.roomId]?.map { member ->
                        if (member.userId == update.userId) member.copy(online = update.online)
                        else member
                    }
                    if (roomMembers != null) map + (update.roomId to roomMembers) else map
                }
            }

            MessageTypes.PRESENCE_TYPING -> {
                val indicator = gson.fromJson(envelope.payload, TypingIndicator::class.java)
                val username = indicator.username ?: return
                val key = "${indicator.roomId}:$username"

                if (indicator.typing) {
                    _typingUsers.update { map ->
                        val users = map[indicator.roomId].orEmpty() + username
                        map + (indicator.roomId to users)
                    }
                    typingTimers[key]?.cancel()
                    typingTimers[key] = scope.launch {
                        delay(3000)
                        _typingUsers.update { map ->
                            val users = map[indicator.roomId].orEmpty() - username
                            if (users.isEmpty()) map - indicator.roomId
                            else map + (indicator.roomId to users)
                        }
                    }
                } else {
                    typingTimers[key]?.cancel()
                    _typingUsers.update { map ->
                        val users = map[indicator.roomId].orEmpty() - username
                        if (users.isEmpty()) map - indicator.roomId
                        else map + (indicator.roomId to users)
                    }
                }
            }

            MessageTypes.SYSTEM_ERROR -> {
                val error = gson.fromJson(envelope.payload, SystemError::class.java)
                _errors.tryEmit(error)
            }
        }
    }

    fun connect(token: String) {
        webSocket.connect(token)
    }

    fun disconnect() {
        webSocket.disconnect()
    }

    fun requestRoomList() {
        webSocket.sendEmpty(MessageTypes.ROOM_LIST)
    }

    fun createRoom(name: String) {
        webSocket.sendTyped(MessageTypes.ROOM_CREATE, RoomCreate(name))
    }

    fun joinRoom(roomId: String) {
        webSocket.sendTyped(MessageTypes.ROOM_JOIN, RoomJoin(roomId))
    }

    fun leaveRoom(roomId: String) {
        webSocket.sendTyped(MessageTypes.ROOM_LEAVE, RoomLeave(roomId))
    }

    fun sendMessage(roomId: String, content: String) {
        webSocket.sendTyped(MessageTypes.CHAT_SEND, ChatSend(roomId, content))
    }

    fun editMessage(messageId: String, content: String) {
        webSocket.sendTyped(MessageTypes.CHAT_EDIT, ChatEdit(messageId, content))
    }

    fun requestHistory(roomId: String, before: String? = null, limit: Int? = null) {
        webSocket.sendTyped(MessageTypes.CHAT_HISTORY, ChatHistory(roomId, before, limit))
    }

    fun requestMembers(roomId: String) {
        webSocket.sendTyped(MessageTypes.ROOM_MEMBERS, RoomMembers(roomId))
    }

    fun sendTyping(roomId: String, typing: Boolean) {
        webSocket.sendTyped(MessageTypes.PRESENCE_TYPING, TypingIndicator(roomId, typing = typing))
    }
}
