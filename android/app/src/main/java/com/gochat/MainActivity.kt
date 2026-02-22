package com.gochat

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import com.gochat.ui.navigation.GoChatNavGraph
import com.gochat.ui.theme.GoChatTheme

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        val container = (application as GoChatApp).container
        setContent {
            GoChatTheme {
                GoChatNavGraph(container = container)
            }
        }
    }
}
