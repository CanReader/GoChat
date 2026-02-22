package com.gochat.data.model

import com.google.gson.annotations.SerializedName

data class PresenceUpdate(
    @SerializedName("user_id") val userId: String,
    @SerializedName("username") val username: String,
    @SerializedName("room_id") val roomId: String,
    @SerializedName("online") val online: Boolean
)

data class TypingIndicator(
    @SerializedName("room_id") val roomId: String,
    @SerializedName("user_id") val userId: String? = null,
    @SerializedName("username") val username: String? = null,
    @SerializedName("typing") val typing: Boolean
)
