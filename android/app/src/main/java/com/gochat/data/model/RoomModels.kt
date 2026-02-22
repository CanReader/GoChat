package com.gochat.data.model

import com.google.gson.annotations.SerializedName

data class RoomCreate(
    @SerializedName("name") val name: String
)

data class RoomJoin(
    @SerializedName("room_id") val roomId: String
)

data class RoomLeave(
    @SerializedName("room_id") val roomId: String
)

data class RoomInfo(
    @SerializedName("id") val id: String,
    @SerializedName("name") val name: String,
    @SerializedName("created_by") val createdBy: String,
    @SerializedName("created_at") val createdAt: String
)

data class RoomListResponse(
    @SerializedName("rooms") val rooms: List<RoomInfo>
)

data class RoomMembers(
    @SerializedName("room_id") val roomId: String
)

data class RoomMembersResponse(
    @SerializedName("room_id") val roomId: String,
    @SerializedName("members") val members: List<MemberInfo>
)

data class MemberInfo(
    @SerializedName("user_id") val userId: String,
    @SerializedName("username") val username: String,
    @SerializedName("online") val online: Boolean
)
