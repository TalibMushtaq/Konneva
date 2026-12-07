package dev.konneva.android

import android.net.Network
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.IOException
import java.net.HttpURLConnection
import java.net.Inet4Address
import java.net.InetAddress
import java.net.URL
import java.net.URLEncoder

sealed interface ProbeResult {
    data object Internet : ProbeResult
    data object Portal : ProbeResult
    data object NoInternet : ProbeResult
    data class Error(val detail: String) : ProbeResult
}

sealed interface LoginResult {
    data object Success : LoginResult
    data object AlreadyAuthenticated : LoginResult
    data object InvalidCredentials : LoginResult
    data object SessionLimit : LoginResult
    data class Blocked(val detail: String) : LoginResult
    data class Transient(val detail: String) : LoginResult
    data class Unexpected(val detail: String) : LoginResult
}

/**
 * Credential-free probes and the single Sophos login POST. Connections are
 * opened on the Wi-Fi Network object so Android does not route them over
 * cellular data or a VPN.
 */
class PortalClient {
    suspend fun probe(snapshot: WifiSnapshot, host: String, port: Int): ProbeResult =
        withContext(Dispatchers.IO) {
            try {
                if (httpsProbe(snapshot.network)) return@withContext ProbeResult.Internet
            } catch (_: Exception) {
                // Fall through to HTTP; captive portals commonly break TLS.
            }

            try {
                if (httpProbe(snapshot.network)) return@withContext ProbeResult.Internet
                return@withContext ProbeResult.Portal
            } catch (_: Exception) {
                // Try the portal root as the final signal before "no internet".
            }

            try {
                val connection = open(snapshot.network, "http://$host:$port/")
                connection.connect()
                val code = connection.responseCode
                connection.disconnect()
                if (code in 200..399) ProbeResult.Portal else ProbeResult.NoInternet
            } catch (_: Exception) {
                ProbeResult.NoInternet
            }
        }

    suspend fun login(
        snapshot: WifiSnapshot,
        host: String,
        port: Int,
        username: String,
        password: String,
    ): LoginResult = withContext(Dispatchers.IO) {
        val address = runCatching { InetAddress.getByName(host) }.getOrNull() as? Inet4Address
        if (address == null || !isPrivate(address)) {
            return@withContext LoginResult.Unexpected("Portal host must be a private IPv4 address")
        }

        val body = listOf(
            "mode" to "191",
            "username" to username,
            "password" to password,
            "a" to System.currentTimeMillis().toString(),
            "producttype" to "0",
        ).joinToString("&") { (key, value) ->
            "${encode(key)}=${encode(value)}"
        }

        val connection = try {
            open(snapshot.network, "http://${address.hostAddress}:$port/login.xml")
        } catch (error: Exception) {
            return@withContext LoginResult.Transient(error.message ?: "connection failed")
        }

        try {
            connection.requestMethod = "POST"
            connection.doOutput = true
            connection.setRequestProperty(
                "Content-Type",
                "application/x-www-form-urlencoded; charset=UTF-8",
            )
            connection.setFixedLengthStreamingMode(body.toByteArray(Charsets.UTF_8).size)
            connection.outputStream.use { it.write(body.toByteArray(Charsets.UTF_8)) }

            val code = connection.responseCode
            if (code >= 500) return@withContext LoginResult.Transient("HTTP $code")
            if (code !in 200..299) {
                return@withContext LoginResult.Unexpected("unexpected HTTP $code")
            }

            val text = connection.inputStream
                .bufferedReader(Charsets.UTF_8)
                .use { reader -> reader.readText().take(64 * 1024) }
            classifyResponse(text)
        } catch (error: IOException) {
            LoginResult.Transient(error.message ?: "network error")
        } catch (error: Exception) {
            LoginResult.Unexpected(error.message ?: "unexpected response")
        } finally {
            connection.disconnect()
        }
    }

    private fun httpsProbe(network: Network): Boolean {
        val connection = open(network, "https://connectivitycheck.gstatic.com/generate_204")
        return try {
            connection.connect()
            connection.responseCode == 204
        } finally {
            connection.disconnect()
        }
    }

    private fun httpProbe(network: Network): Boolean {
        val connection = open(network, "http://connectivitycheck.gstatic.com/generate_204")
        return try {
            connection.connect()
            connection.responseCode == 204
        } finally {
            connection.disconnect()
        }
    }

    private fun open(network: Network, url: String): HttpURLConnection =
        (network.openConnection(URL(url)) as HttpURLConnection).apply {
            connectTimeout = 6_000
            readTimeout = 8_000
            instanceFollowRedirects = false
            useCaches = false
            setRequestProperty("User-Agent", "Konneva-Android/${BuildConfig.VERSION_NAME}")
        }

    private fun classifyResponse(body: String): LoginResult {
        val status = Regex("<status>\\s*([^<]+)\\s*</status>", RegexOption.IGNORE_CASE)
            .find(body)
            ?.groupValues
            ?.getOrNull(1)
            ?.trim()
            ?: return LoginResult.Unexpected("portal response had no status")
        val message = Regex("<message>\\s*([^<]*)\\s*</message>", RegexOption.IGNORE_CASE)
            .find(body)
            ?.groupValues
            ?.getOrNull(1)
            ?.trim()

        return when {
            status.equals("LIVE", ignoreCase = true) -> {
                if (message?.contains("already", ignoreCase = true) == true) {
                    LoginResult.AlreadyAuthenticated
                } else {
                    LoginResult.Success
                }
            }
            status.equals("LOGIN", ignoreCase = true) -> classifyFailure(message)
            status.equals("CHALLENGE", ignoreCase = true) ->
                LoginResult.Unexpected("portal requires a challenge/OTP")
            else -> LoginResult.Unexpected("unknown portal status")
        }
    }

    private fun classifyFailure(message: String?): LoginResult {
        val text = message.orEmpty().lowercase()
        return when {
            "maximum login limit" in text ||
                "session limit" in text ||
                ("concurrent" in text && "limit" in text) -> LoginResult.SessionLimit
            "data transfer" in text ||
                "data limit" in text ||
                "data usage" in text ||
                "usage limit" in text ||
                "fair usage" in text -> LoginResult.Blocked("Account is over its usage limit")
            else -> LoginResult.InvalidCredentials
        }
    }

    private fun isPrivate(address: Inet4Address): Boolean =
        address.isSiteLocalAddress || address.isLinkLocalAddress || address.isLoopbackAddress

    private fun encode(value: String): String = URLEncoder.encode(value, "UTF-8")
}
