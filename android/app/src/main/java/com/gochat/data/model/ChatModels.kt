package com.gochat.data.model

import com.google.gson.annotations.SerializedName

data class ChatSend(
    @SerializedName("room_id") val roomId: String,
    @SerializedName("content") val content: String
)

data class ChatMessage(
    @SerializedName("id") val id: String,
    @SerializedName("room_id") val roomId: String,
    @SerializedName("user_id") val userId: String,
    @SerializedName("username") val username: String,
    @SerializedName("content") val content: String,
    @SerializedName("edited_at") val editedAt: String? = null,
    @SerializedName("created_at") val createdAt: String
)

data class ChatEdit(
    @SerializedName("message_id") val messageId: String,
    @SerializedName("content") val content: String
)

data class ChatHistory(
    @SerializedName("room_id") val roomId: String,
    @SerializedName("before") val before: String? = null,
    @SerializedName("limit") val limit: Int? = null
)

data class ChatHistoryResponse(
    @SerializedName("room_id") val roomId: String,
    @SerializedName("messages") val messages: List<ChatMessage>,
    @SerializedName("has_more") val hasMore: Boolean
)
