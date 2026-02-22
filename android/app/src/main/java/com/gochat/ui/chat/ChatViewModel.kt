package com.gochat.ui.chat

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import com.gochat.data.model.ChatMessage
import com.gochat.data.model.MemberInfo
import com.gochat.data.model.RoomInfo
import com.gochat.data.repository.AuthRepository
import com.gochat.data.repository.ChatRepository
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.*
import kotlinx.coroutines.launch

data class ChatUiState(
    val rooms: List<RoomInfo> = emptyList(),
    val selectedRoom: RoomInfo? = null,
    val messages: List<ChatMessage> = emptyList(),
    val members: List<MemberInfo> = emptyList(),
    val typingUsers: Set<String> = emptySet(),
    val connected: Boolean = false,
    val username: String = "",
    val userId: String = "",
    val error: String? = null
)

private data class ExtraState(
    val members: Map<String, List<MemberInfo>>,
    val typing: Map<String, Set<String>>,
    val connected: Boolean,
    val error: String?
)

class ChatViewModel(
    private val chatRepository: ChatRepository,
    private val authRepository: AuthRepository
) : ViewModel() {

    private val _selectedRoomId = MutableStateFlow<String?>(null)
    private val _username = MutableStateFlow("")
    private val _userId = MutableStateFlow("")
    private val _error = MutableStateFlow<String?>(null)

    private val coreFlow = combine(
        chatRepository.rooms,
        _selectedRoomId,
        chatRepository.messages
    ) { rooms, selectedId, allMessages -> Triple(rooms, selectedId, allMessages) }

    private val extraFlow = combine(
        chatRepository.members,
        chatRepository.typingUsers,
        chatRepository.connected,
        _error
    ) { members, typing, connected, error -> ExtraState(members, typing, connected, error) }

    val uiState: StateFlow<ChatUiState> = combine(coreFlow, extraFlow) { (rooms, selectedId, allMessages), extra ->
        val selectedRoom = rooms.find { it.id == selectedId }
        val messages = if (selectedId != null) allMessages[selectedId].orEmpty() else emptyList()
        val members = if (selectedId != null) extra.members[selectedId].orEmpty() else emptyList()
        val typing = if (selectedId != null) {
            (extra.typing[selectedId].orEmpty() - _username.value)
        } else emptySet()

        ChatUiState(
            rooms = rooms,
            selectedRoom = selectedRoom,
            messages = messages,
            members = members,
            typingUsers = typing,
            connected = extra.connected,
            username = _username.value,
            userId = _userId.value,
            error = extra.error
        )
    }.stateIn(viewModelScope, SharingStarted.WhileSubscribed(5000), ChatUiState())

    private var typingJob: Job? = null

    init {
        viewModelScope.launch {
            val token = authRepository.getToken() ?: return@launch
            _username.value = authRepository.getUsername() ?: ""
            _userId.value = authRepository.getUserId() ?: ""
            chatRepository.connect(token)
        }

        viewModelScope.launch {
            chatRepository.connected.collect { connected ->
                if (connected) {
                    chatRepository.requestRoomList()
                }
            }
        }

        viewModelScope.launch {
            chatRepository.errors.collect { error ->
                _error.value = error.message
                delay(3000)
                _error.value = null
            }
        }
    }

    fun selectRoom(room: RoomInfo) {
        _selectedRoomId.value = room.id
        chatRepository.joinRoom(room.id)
        chatRepository.requestHistory(room.id)
        chatRepository.requestMembers(room.id)
    }

    fun sendMessage(content: String) {
        val roomId = _selectedRoomId.value ?: return
        if (content.isBlank()) return
        chatRepository.sendMessage(roomId, content.trim())
        chatRepository.sendTyping(roomId, false)
        typingJob?.cancel()
    }

    fun onTyping() {
        val roomId = _selectedRoomId.value ?: return
        typingJob?.cancel()
        chatRepository.sendTyping(roomId, true)
        typingJob = viewModelScope.launch {
            delay(3000)
            chatRepository.sendTyping(roomId, false)
        }
    }

    fun createRoom(name: String) {
        if (name.isBlank()) return
        chatRepository.createRoom(name.trim())
    }

    fun leaveRoom(roomId: String) {
        if (_selectedRoomId.value == roomId) {
            _selectedRoomId.value = null
        }
        chatRepository.leaveRoom(roomId)
    }

    fun logout() {
        chatRepository.disconnect()
        viewModelScope.launch {
            authRepository.logout()
        }
    }

    fun clearError() {
        _error.value = null
    }

    override fun onCleared() {
        super.onCleared()
        chatRepository.disconnect()
    }
}
