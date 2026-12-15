package dev.konneva.android

import android.Manifest
import android.content.Intent
import android.content.res.Configuration
import android.content.pm.PackageManager
import android.net.Uri
import android.provider.Settings
import android.os.Build
import android.os.Bundle
import android.widget.Toast
import android.view.View
import androidx.activity.result.contract.ActivityResultContracts
import androidx.appcompat.app.AppCompatActivity
import androidx.core.content.ContextCompat
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.lifecycleScope
import androidx.lifecycle.repeatOnLifecycle
import dev.konneva.android.databinding.ActivityMainBinding
import kotlinx.coroutines.launch
import java.net.Inet4Address
import java.net.InetAddress

class MainActivity : AppCompatActivity() {
    private lateinit var binding: ActivityMainBinding
    private lateinit var settingsStore: SettingsStore
    private var pendingStart = false
    private var pendingLogin = false

    private val permissionLauncher = registerForActivityResult(
        ActivityResultContracts.RequestMultiplePermissions(),
    ) { result ->
        val granted = requiredPermissions().all { result[it] == true || hasPermission(it) }
        if (!granted) {
            Toast.makeText(
                this,
                "Notification and Wi-Fi permissions are required for background monitoring.",
                Toast.LENGTH_LONG,
            ).show()
            pendingStart = false
            pendingLogin = false
            return@registerForActivityResult
        }
        if (pendingStart || pendingLogin) {
            val login = pendingLogin
            pendingStart = false
            pendingLogin = false
            startMonitoring(loginNow = login)
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        binding = ActivityMainBinding.inflate(layoutInflater)
        setContentView(binding.root)
        binding.versionLine.text = "v${BuildConfig.VERSION_NAME}"
        settingsStore = SettingsStore(this)

        WindowCompat.setDecorFitsSystemWindows(window, false)
        ViewCompat.setOnApplyWindowInsetsListener(binding.root) { view, insets ->
            val bars = insets.getInsets(
                WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout(),
            )
            view.setPadding(bars.left, bars.top, bars.right, bars.bottom)
            WindowInsetsCompat.CONSUMED
        }
        WindowCompat.getInsetsController(window, window.decorView).apply {
            val dark = (resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK) ==
                Configuration.UI_MODE_NIGHT_YES
            isAppearanceLightStatusBars = !dark
            isAppearanceLightNavigationBars = !dark
        }

        binding.tabs.addOnButtonCheckedListener { _, checkedId, isChecked ->
            if (isChecked) showSection(checkedId == R.id.tabStatus)
        }
        showSection(true)

        binding.save.setOnClickListener { saveSettings(showToast = true) }
        binding.toggle.setOnClickListener {
            if (settingsStore.load().monitoring) {
                stopMonitoring()
            } else {
                requestPermissionsThenStart(loginNow = false)
            }
        }
        binding.loginNow.setOnClickListener {
            requestPermissionsThenStart(loginNow = true)
        }
        binding.appSettings.setOnClickListener {
            startActivity(
                Intent(
                    Settings.ACTION_APPLICATION_DETAILS_SETTINGS,
                    Uri.fromParts("package", packageName, null),
                ),
            )
        }
        binding.useCurrentWifi.setOnClickListener { useCurrentWiFi() }
        binding.openWifiSettings.setOnClickListener {
            startActivity(Intent(Settings.ACTION_WIFI_SETTINGS))
        }

        lifecycleScope.launch {
            repeatOnLifecycle(Lifecycle.State.STARTED) {
                KonnevaState.state.collect { render(it) }
            }
        }
    }

    override fun onResume() {
        super.onResume()
        loadSettings()
        updateToggle()
        refreshFacts()
    }

    private fun showSection(status: Boolean) {
        binding.statusSection.visibility = if (status) View.VISIBLE else View.GONE
        binding.settingsSection.visibility = if (status) View.GONE else View.VISIBLE
    }

    private fun refreshFacts() {
        val settings = settingsStore.load()
        val network = NetworkReader(this).read()
        val snapshot = (network as? NetworkState.Wifi)?.snapshot
        val host = if (settings.useGateway) snapshot?.gateway ?: settings.portalHost else settings.portalHost
        binding.statusSsid.text = snapshot?.ssid ?: "—"
        binding.statusIp.text = snapshot?.ipv4 ?: "—"
        binding.statusGateway.text = snapshot?.gateway ?: "—"
        binding.statusPortal.text = "$host:${settings.portalPort}"
    }

    private fun useCurrentWiFi() {
        when (val network = NetworkReader(this).read()) {
            is NetworkState.VpnActive -> {
                toast("A VPN is active. Disconnect it, then try again.")
                return
            }
            NetworkState.NotConnected -> {
                toast("Connect to Wi-Fi first, then try again.")
                return
            }
            is NetworkState.Wifi -> {
                val snapshot = network.snapshot
                val ssid = snapshot.ssid
                if (ssid.isNullOrBlank()) {
                    toast("Could not read the Wi-Fi name. Allow Location permission or enter it manually.")
                    return
                }
                binding.ssid.setText(ssid)
                if (binding.useGateway.isChecked && snapshot.gateway != null) {
                    binding.portalHost.setText(snapshot.gateway)
                }
                binding.currentWifiDetails.text =
                    "Name ${snapshot.ssid} · IPv4 ${snapshot.ipv4 ?: "unknown"} · gateway " +
                        "${snapshot.gateway ?: "unknown"}"
                binding.currentWifiDetails.visibility = View.VISIBLE
                toast("Using $ssid.")
            }
        }
    }

    private fun loadSettings() {
        val settings = settingsStore.load()
        binding.ssid.setText(settings.ssid)
        binding.portalHost.setText(settings.portalHost)
        binding.portalPort.setText(settings.portalPort.toString())
        binding.username.setText(settings.username)
        binding.useGateway.isChecked = settings.useGateway
        binding.startOnBoot.isChecked = settings.startOnBoot
        binding.sharePresence.isChecked = settings.sharePresence
        binding.password.setText("")
        binding.passwordLayout.hint = if (settingsStore.hasPassword()) {
            "Saved password — leave blank to keep"
        } else {
            "Password"
        }

        if (settings.ssid.isBlank()) {
            val network = NetworkReader(this).read()
            if (network is NetworkState.Wifi && network.snapshot.ssid != null) {
                binding.ssid.setText(network.snapshot.ssid)
            }
        }
    }

    private fun updateToggle() {
        binding.toggle.text = if (settingsStore.load().monitoring) "Stop" else "Start"
    }

    private fun render(state: UiState) {
        binding.statusTitle.text = state.title
        binding.statusDetail.text = state.detail
        val color = when (state.tone) {
            Tone.OK -> R.color.green
            Tone.BUSY -> R.color.teal
            Tone.WARN -> R.color.warning
            Tone.ERROR -> R.color.danger
            Tone.IDLE -> R.color.muted
        }
        binding.statusTitle.setTextColor(ContextCompat.getColor(this, color))
        binding.connection.setPhase(state.phase)
        refreshFacts()
    }

    private fun saveSettings(showToast: Boolean): KonnevaSettings? {
        val ssid = binding.ssid.text?.toString()?.trim().orEmpty()
        val host = binding.portalHost.text?.toString()?.trim().orEmpty()
        val port = binding.portalPort.text?.toString()?.toIntOrNull()
        val username = binding.username.text?.toString()?.trim().orEmpty()
        val newPassword = binding.password.text?.toString().orEmpty()

        if (ssid.isBlank()) {
            toast("Enter the campus Wi-Fi name (SSID).")
            return null
        }
        if (!isPrivateIpv4(host)) {
            toast("Portal host must be a private IPv4 address.")
            return null
        }
        if (port == null || port !in 1..65535) {
            toast("Portal port must be between 1 and 65535.")
            return null
        }
        if (username.isBlank()) {
            toast("Enter the portal username.")
            return null
        }
        if (newPassword.isBlank() && !settingsStore.hasPassword()) {
            toast("Enter the portal password.")
            return null
        }

        // If the user typed a band variant, store the network name that is
        // actually connected so the next launch is exact and the UI agrees.
        val currentSsid = (NetworkReader(this).read() as? NetworkState.Wifi)?.snapshot?.ssid
        val storedSsid = if (currentSsid != null && SsidMatcher.matches(ssid, currentSsid)) {
            currentSsid
        } else {
            ssid
        }
        binding.ssid.setText(storedSsid)

        val settings = KonnevaSettings(
            ssid = storedSsid,
            portalHost = host,
            portalPort = port,
            username = username,
            useGateway = binding.useGateway.isChecked,
            monitoring = settingsStore.load().monitoring,
            startOnBoot = binding.startOnBoot.isChecked,
            sharePresence = binding.sharePresence.isChecked,
        )
        settingsStore.save(settings, newPassword.takeIf { it.isNotBlank() })
        binding.password.setText("")
        binding.passwordLayout.hint = if (settingsStore.hasPassword()) {
            "Saved password — leave blank to keep"
        } else {
            "Password"
        }
        if (showToast) {
            toast("Saved.")
            binding.tabs.check(R.id.tabStatus)
            refreshFacts()
        }
        return settings
    }

    private fun requestPermissionsThenStart(loginNow: Boolean) {
        if (saveSettings(showToast = false) == null) {
            binding.tabs.check(R.id.tabSettings)
            return
        }
        pendingLogin = loginNow
        pendingStart = true
        val missing = requiredPermissions().filterNot(::hasPermission)
        if (missing.isEmpty()) {
            pendingStart = false
            pendingLogin = false
            startMonitoring(loginNow)
        } else {
            permissionLauncher.launch(missing.toTypedArray())
        }
    }

    private fun startMonitoring(loginNow: Boolean) {
        settingsStore.setMonitoring(true)
        KonnevaService.start(
            this,
            if (loginNow) KonnevaService.ACTION_LOGIN_NOW else null,
        )
        updateToggle()
        binding.tabs.check(R.id.tabStatus)
        refreshFacts()
        toast(if (loginNow) "Login attempt requested." else "Monitoring started.")
    }

    private fun stopMonitoring() {
        settingsStore.setMonitoring(false)
        KonnevaService.stop(this)
        updateToggle()
        toast("Monitoring stopped.")
    }

    private fun requiredPermissions(): List<String> = buildList {
        add(Manifest.permission.ACCESS_COARSE_LOCATION)
        add(Manifest.permission.ACCESS_FINE_LOCATION)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            add(Manifest.permission.POST_NOTIFICATIONS)
            add(Manifest.permission.NEARBY_WIFI_DEVICES)
        }
    }

    private fun hasPermission(permission: String): Boolean =
        ContextCompat.checkSelfPermission(this, permission) == PackageManager.PERMISSION_GRANTED

    private fun isPrivateIpv4(host: String): Boolean {
        val address = runCatching { InetAddress.getByName(host) }.getOrNull() as? Inet4Address
            ?: return false
        return address.isSiteLocalAddress || address.isLinkLocalAddress || address.isLoopbackAddress
    }

    private fun toast(message: String) {
        Toast.makeText(this, message, Toast.LENGTH_SHORT).show()
    }
}
