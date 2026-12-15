package dev.konneva.android

internal class WifiLoginState {
    private var lastCampusSsid: String? = null

    var isAutomaticLoginPaused = false
        private set

    fun observeCampus(ssid: String?): Boolean {
        if (ssid == null || lastCampusSsid?.let { SsidMatcher.matches(it, ssid) } == true) {
            return false
        }
        lastCampusSsid = ssid
        resumeAutomaticLogin()
        return true
    }

    fun pauseAutomaticLogin() {
        isAutomaticLoginPaused = true
    }

    fun resumeAutomaticLogin() {
        isAutomaticLoginPaused = false
    }
}
