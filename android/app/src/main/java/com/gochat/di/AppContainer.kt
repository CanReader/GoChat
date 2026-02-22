package com.gochat.di

import android.content.Context
import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import com.gochat.data.local.TokenStore
import com.gochat.data.remote.AuthApi
import com.gochat.data.remote.ChatWebSocket
import com.gochat.data.repository.AuthRepository
import com.gochat.data.repository.ChatRepository
import com.gochat.ui.auth.AuthViewModel
import com.gochat.ui.chat.ChatViewModel
import com.google.gson.Gson
import okhttp3.OkHttpClient
import okhttp3.logging.HttpLoggingInterceptor
import retrofit2.Retrofit
import retrofit2.converter.gson.GsonConverterFactory

class AppContainer(context: Context) {

    companion object {
        private const val BASE_URL = "http://10.0.2.2:1919"
        private const val WS_URL = "ws://10.0.2.2:1919"
    }

    val gson: Gson = Gson()

    private val okHttpClient: OkHttpClient = OkHttpClient.Builder()
        .addInterceptor(HttpLoggingInterceptor().apply {
            level = HttpLoggingInterceptor.Level.BODY
        })
        .build()

    private val retrofit: Retrofit = Retrofit.Builder()
        .baseUrl(BASE_URL)
        .client(okHttpClient)
        .addConverterFactory(GsonConverterFactory.create(gson))
        .build()

    val authApi: AuthApi = retrofit.create(AuthApi::class.java)
    val tokenStore: TokenStore = TokenStore(context)
    val authRepository: AuthRepository = AuthRepository(authApi, tokenStore)
    val chatWebSocket: ChatWebSocket = ChatWebSocket(WS_URL, gson)
    val chatRepository: ChatRepository = ChatRepository(chatWebSocket, gson)

    val authViewModelFactory: ViewModelProvider.Factory = object : ViewModelProvider.Factory {
        @Suppress("UNCHECKED_CAST")
        override fun <T : ViewModel> create(modelClass: Class<T>): T {
            return AuthViewModel(authRepository) as T
        }
    }

    val chatViewModelFactory: ViewModelProvider.Factory = object : ViewModelProvider.Factory {
        @Suppress("UNCHECKED_CAST")
        override fun <T : ViewModel> create(modelClass: Class<T>): T {
            return ChatViewModel(chatRepository, authRepository) as T
        }
    }
}
