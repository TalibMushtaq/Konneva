package dev.konneva.android

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

enum class Tone { IDLE, OK, BUSY, WARN, ERROR }

data class UiState(
    val title: String = "Starting…",
    val detail: String = "Konneva has not checked the network yet.",
    val tone: Tone = Tone.IDLE,
)

/**
 * Process-local status shared by the foreground service and the activity.
 * Nothing here is persisted; the service is the source of truth.
 */
object KonnevaState {
    private val _state = MutableStateFlow(UiState())
    val state: StateFlow<UiState> = _state.asStateFlow()

    fun update(title: String, detail: String, tone: Tone) {
        _state.value = UiState(title, detail, tone)
    }
}
