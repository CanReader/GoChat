package com.gochat.ui.chat

import androidx.compose.foundation.layout.*
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Menu
import androidx.compose.material.icons.filled.People
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.gochat.ui.chat.components.*
import kotlinx.coroutines.launch

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ChatScreen(
    viewModel: ChatViewModel,
    onLogout: () -> Unit
) {
    val uiState by viewModel.uiState.collectAsState()
    val drawerState = rememberDrawerState(DrawerValue.Closed)
    val scope = rememberCoroutineScope()
    var showCreateRoom by remember { mutableStateOf(false) }
    var showMembers by remember { mutableStateOf(false) }

    ModalNavigationDrawer(
        drawerState = drawerState,
        drawerContent = {
            RoomDrawer(
                rooms = uiState.rooms,
                selectedRoomId = uiState.selectedRoom?.id,
                username = uiState.username,
                connected = uiState.connected,
                onRoomSelected = { room ->
                    viewModel.selectRoom(room)
                    scope.launch { drawerState.close() }
                },
                onCreateRoom = { showCreateRoom = true },
                onLogout = {
                    viewModel.logout()
                    onLogout()
                }
            )
        }
    ) {
        Scaffold(
            topBar = {
                TopAppBar(
                    title = {
                        Column {
                            Text(
                                text = uiState.selectedRoom?.let { "# ${it.name}" } ?: "GoChat",
                                style = MaterialTheme.typography.titleMedium
                            )
                            if (!uiState.connected) {
                                Text(
                                    text = "Reconnecting...",
                                    style = MaterialTheme.typography.bodySmall,
                                    color = MaterialTheme.colorScheme.error
                                )
                            }
                        }
                    },
                    navigationIcon = {
                        IconButton(onClick = { scope.launch { drawerState.open() } }) {
                            Icon(Icons.Default.Menu, contentDescription = "Open rooms")
                        }
                    },
                    actions = {
                        if (uiState.selectedRoom != null) {
                            IconButton(onClick = { showMembers = true }) {
                                Icon(Icons.Default.People, contentDescription = "Members")
                            }
                        }
                    },
                    colors = TopAppBarDefaults.topAppBarColors(
                        containerColor = MaterialTheme.colorScheme.surfaceColorAtElevation(3.dp)
                    )
                )
            }
        ) { padding ->
            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(padding)
            ) {
                if (uiState.selectedRoom != null) {
                    MessageList(
                        messages = uiState.messages,
                        currentUserId = uiState.userId,
                        modifier = Modifier.weight(1f)
                    )

                    TypingIndicator(typingUsers = uiState.typingUsers)

                    MessageInput(
                        onSendMessage = { viewModel.sendMessage(it) },
                        onTyping = { viewModel.onTyping() },
                        enabled = uiState.connected
                    )
                } else {
                    Box(
                        modifier = Modifier.fillMaxSize(),
                        contentAlignment = Alignment.Center
                    ) {
                        Text(
                            text = "Select a room to start chatting",
                            style = MaterialTheme.typography.bodyLarge,
                            color = MaterialTheme.colorScheme.onSurfaceVariant
                        )
                    }
                }
            }

            uiState.error?.let { error ->
                Snackbar(
                    modifier = Modifier.padding(16.dp),
                    action = {
                        TextButton(onClick = { viewModel.clearError() }) {
                            Text("Dismiss")
                        }
                    }
                ) {
                    Text(error)
                }
            }
        }
    }

    if (showCreateRoom) {
        CreateRoomDialog(
            onDismiss = { showCreateRoom = false },
            onCreate = { name -> viewModel.createRoom(name) }
        )
    }

    if (showMembers && uiState.selectedRoom != null) {
        MembersSheet(
            members = uiState.members,
            onDismiss = { showMembers = false }
        )
    }
}
