package com.gochat.data.model

import com.google.gson.JsonElement
import com.google.gson.annotations.SerializedName

data class Envelope(
    @SerializedName("type") val type: String,
    @SerializedName("payload") val payload: JsonElement,
    @SerializedName("timestamp") val timestamp: String? = null
)
