package dev.konneva.android

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class WifiLoginStateTest {
    @Test
    fun sameCampusRemainsPausedAfterDisconnect() {
        val state = WifiLoginState()
        state.observeCampus("Campus WiFi")
        state.pauseAutomaticLogin()

        state.observeCampus(null)
        state.observeCampus("Campus WiFi")

        assertTrue(state.isAutomaticLoginPaused)
    }

    @Test
    fun campusBandChangeKeepsPause() {
        val state = WifiLoginState()
        state.observeCampus("Campus WiFi")
        state.pauseAutomaticLogin()

        state.observeCampus("Campus WiFi 5G (T)")

        assertTrue(state.isAutomaticLoginPaused)
    }

    @Test
    fun differentCampusCanTryAutomatically() {
        val state = WifiLoginState()
        state.observeCampus("Campus WiFi")
        state.pauseAutomaticLogin()

        state.observeCampus("Other Campus")

        assertFalse(state.isAutomaticLoginPaused)
    }

    @Test
    fun explicitResumeClearsPause() {
        val state = WifiLoginState()
        state.observeCampus("Campus WiFi")
        state.pauseAutomaticLogin()

        state.resumeAutomaticLogin()

        assertFalse(state.isAutomaticLoginPaused)
    }
}
