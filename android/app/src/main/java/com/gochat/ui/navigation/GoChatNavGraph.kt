package com.gochat.ui.navigation

import androidx.compose.runtime.*
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.rememberNavController
import com.gochat.di.AppContainer
import com.gochat.ui.auth.AuthViewModel
import com.gochat.ui.auth.LoginScreen
import com.gochat.ui.auth.RegisterScreen
import com.gochat.ui.chat.ChatScreen
import com.gochat.ui.chat.ChatViewModel
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking

@Composable
fun GoChatNavGraph(container: AppContainer) {
    val navController = rememberNavController()

    val startDestination = remember {
        val token = runBlocking { container.tokenStore.token.first() }
        if (token != null) Routes.CHAT else Routes.LOGIN
    }

    NavHost(navController = navController, startDestination = startDestination) {
        composable(Routes.LOGIN) {
            val viewModel: AuthViewModel = viewModel(factory = container.authViewModelFactory)
            LoginScreen(
                viewModel = viewModel,
                onLoginSuccess = {
                    navController.navigate(Routes.CHAT) {
                        popUpTo(Routes.LOGIN) { inclusive = true }
                    }
                },
                onNavigateToRegister = {
                    navController.navigate(Routes.REGISTER)
                }
            )
        }

        composable(Routes.REGISTER) {
            val viewModel: AuthViewModel = viewModel(factory = container.authViewModelFactory)
            RegisterScreen(
                viewModel = viewModel,
                onRegisterSuccess = {
                    navController.navigate(Routes.CHAT) {
                        popUpTo(Routes.LOGIN) { inclusive = true }
                    }
                },
                onNavigateToLogin = {
                    navController.popBackStack()
                }
            )
        }

        composable(Routes.CHAT) {
            val viewModel: ChatViewModel = viewModel(factory = container.chatViewModelFactory)
            ChatScreen(
                viewModel = viewModel,
                onLogout = {
                    navController.navigate(Routes.LOGIN) {
                        popUpTo(Routes.CHAT) { inclusive = true }
                    }
                }
            )
        }
    }
}
