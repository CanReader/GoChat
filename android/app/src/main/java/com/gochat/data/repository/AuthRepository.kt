package com.gochat.data.repository

import com.gochat.data.local.TokenStore
import com.gochat.data.model.AuthRequest
import com.gochat.data.model.AuthResponse
import com.gochat.data.remote.AuthApi

class AuthRepository(
    private val authApi: AuthApi,
    private val tokenStore: TokenStore
) {
    suspend fun login(username: String, password: String): Result<AuthResponse> {
        return try {
            val response = authApi.login(AuthRequest(username, password))
            tokenStore.save(response.token, response.userId, response.username)
            Result.success(response)
        } catch (e: Exception) {
            Result.failure(e)
        }
    }

    suspend fun register(username: String, password: String): Result<AuthResponse> {
        return try {
            val response = authApi.register(AuthRequest(username, password))
            tokenStore.save(response.token, response.userId, response.username)
            Result.success(response)
        } catch (e: Exception) {
            Result.failure(e)
        }
    }

    suspend fun logout() {
        tokenStore.clear()
    }

    suspend fun getToken(): String? = tokenStore.getToken()
    suspend fun getUserId(): String? = tokenStore.getUserId()
    suspend fun getUsername(): String? = tokenStore.getUsername()
}
