package dev.konneva.android

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.provider.Settings
import android.os.Build
import android.os.Bundle
import android.widget.Toast
import androidx.activity.result.contract.ActivityResultContracts
import androidx.appcompat.app.AppCompatActivity
import androidx.core.content.ContextCompat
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
        settingsStore = SettingsStore(this)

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
    }

    private fun loadSettings() {
        val settings = settingsStore.load()
        binding.ssid.setText(settings.ssid)
        binding.portalHost.setText(settings.portalHost)
        binding.portalPort.setText(settings.portalPort.toString())
        binding.username.setText(settings.username)
        binding.useGateway.isChecked = settings.useGateway
        binding.startOnBoot.isChecked = settings.startOnBoot
        binding.password.setText("")
        binding.password.hint = if (settingsStore.hasPassword()) {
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
    }

    private fun saveSettings(showToast: Boolean): KonnevaSettings? {
        val ssid = binding.ssid.text?.toString()?.trim().orEmpty()
        val host = binding.portalHost.text?.toString()?.trim().orEmpty()
        val port = binding.portalPort.text?.toString()?.toIntOrNull()
        val username = binding.username.text?.toString()?.trim().orEmpty()
        val newPassword = binding.password.text?.toString().orEmpty()

        if (ssid.isBlank()) {
            toast("Enter the campus Wi-Fi SSID.")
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

        val settings = KonnevaSettings(
            ssid = ssid,
            portalHost = host,
            portalPort = port,
            username = username,
            useGateway = binding.useGateway.isChecked,
            monitoring = settingsStore.load().monitoring,
            startOnBoot = binding.startOnBoot.isChecked,
        )
        settingsStore.save(settings, newPassword.takeIf { it.isNotBlank() })
        binding.password.setText("")
        binding.password.hint = if (settingsStore.hasPassword()) {
            "Saved password — leave blank to keep"
        } else {
            "Password"
        }
        if (showToast) toast("Saved.")
        return settings
    }

    private fun requestPermissionsThenStart(loginNow: Boolean) {
        if (saveSettings(showToast = false) == null) return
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
