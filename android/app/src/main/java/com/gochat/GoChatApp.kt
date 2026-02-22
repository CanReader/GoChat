package com.gochat

import android.app.Application
import com.gochat.di.AppContainer

class GoChatApp : Application() {

    lateinit var container: AppContainer
        private set

    override fun onCreate() {
        super.onCreate()
        container = AppContainer(this)
    }
}
