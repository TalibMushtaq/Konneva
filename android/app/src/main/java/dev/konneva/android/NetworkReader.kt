package dev.konneva.android

import android.content.Context
import android.content.pm.PackageManager
import android.net.ConnectivityManager
import android.net.LinkProperties
import android.net.Network
import android.net.NetworkCapabilities
import android.net.wifi.WifiManager
import androidx.core.content.ContextCompat
import java.net.Inet4Address

data class WifiSnapshot(
    val network: Network,
    val ssid: String?,
    val ipv4: String?,
    val gateway: String?,
)

sealed interface NetworkState {
    data class Wifi(val snapshot: WifiSnapshot) : NetworkState
    data class VpnActive(val detail: String) : NetworkState
    data object NotConnected : NetworkState
}

/**
 * Reads the active Wi-Fi link and its IPv4 gateway. SSID access is permission-
 * gated by Android; when it is unavailable the app can still show and use the
 * gateway, but it will not match a profile automatically.
 */
class NetworkReader(private val context: Context) {
    private val connectivity = context.getSystemService(ConnectivityManager::class.java)

    fun read(): NetworkState {
        val network = connectivity.activeNetwork ?: return NetworkState.NotConnected
        val caps = connectivity.getNetworkCapabilities(network) ?: return NetworkState.NotConnected

        if (caps.hasTransport(NetworkCapabilities.TRANSPORT_VPN)) {
            return NetworkState.VpnActive("A VPN is active; credentials are not sent through it.")
        }
        if (!caps.hasTransport(NetworkCapabilities.TRANSPORT_WIFI)) {
            return NetworkState.NotConnected
        }

        val link = connectivity.getLinkProperties(network)
        return NetworkState.Wifi(
            WifiSnapshot(
                network = network,
                ssid = currentSsid(),
                ipv4 = ipv4(link),
                gateway = defaultGateway(link),
            ),
        )
    }

    private fun currentSsid(): String? {
        if (
            ContextCompat.checkSelfPermission(
                context,
                android.Manifest.permission.ACCESS_FINE_LOCATION,
            ) != PackageManager.PERMISSION_GRANTED
        ) {
            return null
        }

        @Suppress("DEPRECATION")
        val info = context.getSystemService(WifiManager::class.java).connectionInfo ?: return null
        @Suppress("DEPRECATION")
        val raw = info.ssid ?: return null
        if (raw == WifiManager.UNKNOWN_SSID) return null
        return raw.trim('"').takeIf { it.isNotBlank() }
    }

    private fun ipv4(link: LinkProperties?): String? = link
        ?.linkAddresses
        ?.mapNotNull { it.address as? Inet4Address }
        ?.firstOrNull()
        ?.hostAddress

    private fun defaultGateway(link: LinkProperties?): String? = link
        ?.routes
        ?.firstOrNull { it.isDefaultRoute && it.gateway is Inet4Address }
        ?.gateway
        ?.hostAddress
}
