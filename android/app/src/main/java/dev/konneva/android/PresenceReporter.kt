package dev.konneva.android

import org.json.JSONObject
import java.net.HttpURLConnection
import java.net.URL
import kotlin.concurrent.thread

/**
 * Anonymous presence heartbeat. Only a random installation ID, platform and
 * version are sent; credentials, SSID and portal data never enter this class.
 * The request runs on a daemon thread and all failures are ignored.
 */
object PresenceReporter {
    private val URLS = arrayOf(
        "https://konneva.vercel.app/api/presence",
        "https://konneva.dartalib.tech/api/presence",
    )

    fun report(installId: String, version: String, active: Boolean) {
        if (installId.isBlank()) return
        thread(name = "konneva-presence", isDaemon = true) {
            runCatching {
                val body = JSONObject()
                    .put("installId", installId)
                    .put("platform", "android")
                    .put("version", version)
                    .put("active", active)
                    .toString()

                for (url in URLS) {
                    val connection = URL(url).openConnection() as HttpURLConnection
                    connection.requestMethod = "POST"
                    connection.connectTimeout = 5_000
                    connection.readTimeout = 5_000
                    connection.doOutput = true
                    connection.setRequestProperty("Content-Type", "application/json")
                    connection.outputStream.use { it.write(body.toByteArray(Charsets.UTF_8)) }
                    val code = connection.responseCode
                    connection.disconnect()
                    if (code in 200..299) return@thread
                }
            }
        }
    }
}
