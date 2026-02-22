package com.gochat.data.model

import com.google.gson.annotations.SerializedName

data class SystemError(
    @SerializedName("code") val code: String,
    @SerializedName("message") val message: String
)
