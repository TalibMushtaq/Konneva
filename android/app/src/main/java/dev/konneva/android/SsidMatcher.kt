package dev.konneva.android

/**
 * Campus APs often expose one network under band-suffixed names, for example
 * "Alvas WiFi" and "Alvas WiFi 5G (T)". Keep this in sync with the desktop
 * `ssid_matches` helper so both clients agree on the same network.
 */
object SsidMatcher {
    fun matches(configured: String, current: String): Boolean {
        if (configured.trim().equals(current.trim(), ignoreCase = true)) return true
        val expected = base(configured)
        val actual = base(current)
        return expected.isNotEmpty() && expected == actual && expected.length >= 4
    }

    private fun base(value: String): String {
        var text = value.trim().lowercase()
        text = text.replace(Regex("\\([^)]*\\)\\s*$"), "")
        text = text
            .replace("2.4 ghz", "2.4g")
            .replace("5 ghz", "5g")
            .replace("2.4ghz", "2.4g")
            .replace("5ghz", "5g")
        val tokens = Regex("[a-z0-9.]+").findAll(text).map { it.value }.toMutableList()
        while (tokens.lastOrNull() in setOf("5g", "2g", "2.4g", "ghz")) {
            tokens.removeAt(tokens.size - 1)
        }
        return tokens.joinToString(" ")
    }
}
