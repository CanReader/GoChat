package com.gochat.data.remote

import android.util.Log
import com.gochat.data.model.Envelope
import com.gochat.data.model.MessageTypes
import com.google.gson.Gson
import com.google.gson.JsonObject
import kotlinx.coroutines.*
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.StateFlow
import okhttp3.*
import java.time.Instant

class ChatWebSocket(
    private val baseWsUrl: String,
    private val gson: Gson
) {
    companion object {
        private const val TAG = "ChatWebSocket"
        private const val INITIAL_BACKOFF_MS = 1000L
        private const val MAX_BACKOFF_MS = 30000L
    }

    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
    private val client = OkHttpClient.Builder()
        .retryOnConnectionFailure(true)
        .build()

    private var webSocket: WebSocket? = null
    private var token: String? = null
    private var backoffMs = INITIAL_BACKOFF_MS
    private var shouldReconnect = false
    private var reconnectJob: Job? = null

    private val _messages = MutableSharedFlow<Envelope>(extraBufferCapacity = 256)
    val messages: SharedFlow<Envelope> = _messages

    private val _connected = MutableStateFlow(false)
    val connected: StateFlow<Boolean> = _connected

    fun connect(token: String) {
        this.token = token
        shouldReconnect = true
        backoffMs = INITIAL_BACKOFF_MS
        doConnect()
    }

    private fun doConnect() {
        val url = "$baseWsUrl/ws?token=$token"
        val request = Request.Builder().url(url).build()
        webSocket = client.newWebSocket(request, object : WebSocketListener() {
            override fun onOpen(webSocket: WebSocket, response: Response) {
                Log.d(TAG, "Connected")
                _connected.value = true
                backoffMs = INITIAL_BACKOFF_MS
            }

            override fun onMessage(webSocket: WebSocket, text: String) {
                try {
                    val envelope = gson.fromJson(text, Envelope::class.java)
                    if (envelope.type == MessageTypes.SYSTEM_PING) {
                        sendPong()
                        return
                    }
                    _messages.tryEmit(envelope)
                } catch (e: Exception) {
                    Log.e(TAG, "Parse error: ${e.message}")
                }
            }

            override fun onFailure(webSocket: WebSocket, t: Throwable, response: Response?) {
                Log.e(TAG, "Connection failed: ${t.message}")
                _connected.value = false
                scheduleReconnect()
            }

            override fun onClosed(webSocket: WebSocket, code: Int, reason: String) {
                Log.d(TAG, "Connection closed: $reason")
                _connected.value = false
                scheduleReconnect()
            }
        })
    }

    fun send(envelope: Envelope) {
        val json = gson.toJson(envelope)
        webSocket?.send(json)
    }

    fun sendTyped(type: String, payload: Any) {
        val payloadElement = gson.toJsonTree(payload)
        val envelope = Envelope(
            type = type,
            payload = payloadElement,
            timestamp = Instant.now().toString()
        )
        send(envelope)
    }

    fun sendEmpty(type: String) {
        val envelope = Envelope(
            type = type,
            payload = JsonObject(),
            timestamp = Instant.now().toString()
        )
        send(envelope)
    }

    private fun sendPong() {
        val envelope = Envelope(
            type = MessageTypes.SYSTEM_PONG,
            payload = JsonObject(),
            timestamp = Instant.now().toString()
        )
        val json = gson.toJson(envelope)
        webSocket?.send(json)
    }

    private fun scheduleReconnect() {
        if (!shouldReconnect) return
        reconnectJob?.cancel()
        reconnectJob = scope.launch {
            Log.d(TAG, "Reconnecting in ${backoffMs}ms")
            delay(backoffMs)
            backoffMs = (backoffMs * 2).coerceAtMost(MAX_BACKOFF_MS)
            doConnect()
        }
    }

    fun disconnect() {
        shouldReconnect = false
        reconnectJob?.cancel()
        webSocket?.close(1000, "User disconnect")
        webSocket = null
        _connected.value = false
    }
}
