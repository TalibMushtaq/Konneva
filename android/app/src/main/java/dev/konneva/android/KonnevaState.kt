package dev.konneva.android

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

enum class Tone { IDLE, OK, BUSY, WARN, ERROR }

enum class Phase { OFF, CONNECTED, BUSY, AUTH, ERROR, LOCK }

data class UiState(
    val title: String = "Not monitoring",
    val detail: String = "Save your login and tap Start.",
    val tone: Tone = Tone.IDLE,
    val phase: Phase = Phase.OFF,
)

/**
 * Process-local status shared by the foreground service and the activity.
 * Nothing here is persisted; the service is the source of truth.
 */
object KonnevaState {
    private val _state = MutableStateFlow(UiState())
    val state: StateFlow<UiState> = _state.asStateFlow()

    fun update(title: String, detail: String, tone: Tone, phase: Phase) {
        _state.value = UiState(title, detail, tone, phase)
    }
}
