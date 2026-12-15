package dev.konneva.android

import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.net.ConnectivityManager
import android.net.Network
import android.net.NetworkCapabilities
import android.os.Build
import android.os.IBinder
import androidx.core.app.ServiceCompat
import androidx.core.content.ContextCompat
import java.util.concurrent.atomic.AtomicBoolean
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.delay
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withTimeoutOrNull
import kotlin.random.Random

/**
 * A single foreground service owns the Wi-Fi check loop and the one-at-a-time
 * login gate. It uses a network callback for immediate re-checks and a five-
 * minute fallback timer; there is no wakelock and no polling on cellular.
 */
class KonnevaService : Service() {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Default)
    private val checkNow = Channel<Unit>(Channel.CONFLATED)
    private val manualWake = Channel<Unit>(Channel.CONFLATED)
    private val manualRequest = AtomicBoolean(false)
    private val loginMutex = Mutex()
    private val wifiLoginState = WifiLoginState()

    private lateinit var settingsStore: SettingsStore
    private lateinit var networkReader: NetworkReader
    private lateinit var portalClient: PortalClient
    private lateinit var notifications: NotificationHelper

    private var lastCheckMs = 0L
    private var lastSsid: String? = null
    private var networkCallback: ConnectivityManager.NetworkCallback? = null
    private var lastPresenceMs = 0L
    private var presenceActive = false
    private var retryRequested = false
    private var unexpectedRetries = 0

    override fun onCreate() {
        super.onCreate()
        settingsStore = SettingsStore(this)
        networkReader = NetworkReader(this)
        portalClient = PortalClient()
        notifications = NotificationHelper(this)

        val initial = UiState("Starting…", "Preparing Wi-Fi monitoring.", Tone.BUSY, Phase.BUSY)
        KonnevaState.update(initial.title, initial.detail, initial.tone, initial.phase)
        ServiceCompat.startForeground(
            this,
            NotificationHelper.NOTIFICATION_ID,
            notifications.build(initial),
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
                ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE
            } else {
                0
            },
        )

        registerNetworkCallback()
        scope.launch { loop() }
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        when (intent?.action) {
            ACTION_STOP -> {
                settingsStore.setMonitoring(false)
                stopSelf()
                return START_NOT_STICKY
            }
            ACTION_LOGIN_NOW -> {
                manualRequest.set(true)
                // Wake an automatic 20–30 s wait so a manual login starts now.
                manualWake.trySend(Unit)
                checkNow.trySend(Unit)
            }
            else -> {
                settingsStore.setMonitoring(true)
                checkNow.trySend(Unit)
            }
        }
        return START_STICKY
    }

    override fun onDestroy() {
        if (presenceActive) {
            PresenceReporter.report(settingsStore.installId(), BuildConfig.VERSION_NAME, false)
        }
        networkCallback?.let {
            runCatching {
                getSystemService(ConnectivityManager::class.java).unregisterNetworkCallback(it)
            }
        }
        scope.cancel()
        KonnevaState.update("Stopped", "Monitoring is off.", Tone.IDLE, Phase.OFF)
        super.onDestroy()
    }

    override fun onBind(intent: Intent?): IBinder? = null

    private suspend fun loop() {
        while (currentCoroutineContext().isActive) {
            checkOnce()
            withTimeoutOrNull(CHECK_INTERVAL_MS) { checkNow.receive() }
        }
    }

    private suspend fun checkOnce() {
        // Clear any stale wake marker before capturing this cycle's manual flag.
        while (manualWake.tryReceive().isSuccess) {
            // Drain only; a pending manualRequest controls this cycle.
        }
        val manual = manualRequest.getAndSet(false)
        val retry = retryRequested
        retryRequested = false
        val now = System.currentTimeMillis()
        var settings = settingsStore.load()
        val network = networkReader.read()

        // Network callbacks fire for signal/capability changes too. Avoid a
        // probe burst by rate-limiting non-manual event checks; a different
        // SSID and the five-minute loop still pass through.
        val networkSsid = (network as? NetworkState.Wifi)?.snapshot?.ssid
        if (
            !manual &&
            !retry &&
            now - lastCheckMs < CHECK_MIN_INTERVAL_MS &&
            networkSsid == lastSsid
        ) {
            return
        }
        lastCheckMs = now

        val isCampus = networkSsid != null &&
            (settings.ssid.isBlank() || SsidMatcher.matches(settings.ssid, networkSsid))
        if (wifiLoginState.observeCampus(networkSsid.takeIf { isCampus })) {
            unexpectedRetries = 0
        }

        when (network) {
            is NetworkState.VpnActive -> {
                publish("Paused", network.detail, Tone.WARN)
                return
            }
            NetworkState.NotConnected -> {
                lastSsid = null
                publish("Not connected", "Join the campus Wi-Fi in Android settings.", Tone.IDLE)
                return
            }
            is NetworkState.Wifi -> {
                val snapshot = network.snapshot
                val ssid = snapshot.ssid

                if (ssid != null) lastSsid = ssid

                if (settings.ssid.isNotBlank()) {
                    if (ssid == null) {
                        publish(
                            "Wi-Fi name unavailable",
                            "Grant location permission so Konneva can verify the SSID.",
                            Tone.WARN,
                        )
                        return
                    }
                    if (!isCampus) {
                        publish("Different network", "Connected to $ssid, not ${settings.ssid}.", Tone.WARN)
                        return
                    }
                    if (ssid != settings.ssid) {
                        // Keep the saved profile on the current band variant so the
                        // next check and the UI show the network actually in use.
                        settingsStore.save(settings.copy(ssid = ssid), null)
                        settings = settingsStore.load()
                    }
                }

                val host = if (settings.useGateway) snapshot.gateway ?: settings.portalHost else settings.portalHost
                if (host.isNullOrBlank()) {
                    publish("No gateway", "The Wi-Fi network did not provide a portal address.", Tone.WARN)
                    return
                }

                publish("Checking", "Testing internet access on ${ssid ?: "Wi-Fi"}.", Tone.BUSY)
                when (val probe = portalClient.probe(snapshot, host, settings.portalPort)) {
                    ProbeResult.Internet -> {
                        publish("Connected", "Internet is working on ${ssid ?: "Wi-Fi"}.", Tone.OK)
                        reportPresence(true)
                    }
                    ProbeResult.Portal -> attemptLogin(settings, snapshot, host, manual)
                    ProbeResult.NoInternet -> {
                        publish("No internet", "The Wi-Fi has no internet and no portal response.", Tone.ERROR)
                    }
                    is ProbeResult.Error -> publish("Needs attention", probe.detail, Tone.ERROR)
                }
            }
        }
    }

    private fun reportPresence(active: Boolean) {
        val settings = settingsStore.load()
        if (!settings.sharePresence) {
            if (presenceActive) {
                presenceActive = false
                PresenceReporter.report(settingsStore.installId(), BuildConfig.VERSION_NAME, false)
            }
            return
        }
        val now = System.currentTimeMillis()
        if (active && now - lastPresenceMs < PRESENCE_INTERVAL_MS) return
        lastPresenceMs = now
        presenceActive = active
        PresenceReporter.report(settingsStore.installId(), BuildConfig.VERSION_NAME, active)
    }

    private suspend fun attemptLogin(
        settings: KonnevaSettings,
        snapshot: WifiSnapshot,
        host: String,
        manual: Boolean,
    ) {
        if (manual) wifiLoginState.resumeAutomaticLogin()
        if (wifiLoginState.isAutomaticLoginPaused) {
            publish("Login paused", "Open Konneva to retry or update the saved password.", Tone.WARN)
            return
        }

        val password = settingsStore.password()
        if (password.isNullOrEmpty() || settings.username.isBlank()) {
            wifiLoginState.pauseAutomaticLogin()
            publish("Login required", "Save the username and password in Konneva.", Tone.WARN)
            return
        }

        if (!manual) {
            // One random wait replaces the removed cooldown/hourly limiter and
            // gives association/portal setup time; manual login interrupts it.
            val waitMs = Random.nextLong(AUTO_LOGIN_DELAY_MIN_MS, AUTO_LOGIN_DELAY_MAX_MS + 1)
            val interrupted = withTimeoutOrNull(waitMs) { manualWake.receive() }
            if (interrupted != null) return
        }
        publish("Signing in", "Sending one login attempt to the portal.", Tone.BUSY)
        loginMutex.withLock {
            when (
                val result = portalClient.login(
                    snapshot = snapshot,
                    host = host,
                    port = settings.portalPort,
                    username = settings.username,
                    password = password,
                )
            ) {
                LoginResult.Success, LoginResult.AlreadyAuthenticated -> {
                    wifiLoginState.resumeAutomaticLogin()
                    unexpectedRetries = 0
                    publish("Connected", "Portal login succeeded.", Tone.OK)
                    reportPresence(true)
                }
                LoginResult.InvalidCredentials -> {
                    wifiLoginState.pauseAutomaticLogin()
                    publish(
                        "Login rejected",
                        "The portal rejected the saved credentials. Automatic login is paused.",
                        Tone.ERROR,
                    )
                }
                LoginResult.SessionLimit -> {
                    wifiLoginState.pauseAutomaticLogin()
                    publish(
                        "Login limit reached",
                        "Sign out another device or contact IT. Automatic login is paused.",
                        Tone.ERROR,
                    )
                }
                is LoginResult.Blocked -> {
                    wifiLoginState.pauseAutomaticLogin()
                    publish("Account blocked", result.detail, Tone.ERROR)
                }
                is LoginResult.Transient -> {
                    publish(
                        "Will retry",
                        "Temporary login failure; retrying in a few seconds.",
                        Tone.WARN,
                    )
                    scheduleRetry()
                }
                is LoginResult.Unexpected -> {
                    if (unexpectedRetries < 2) {
                        unexpectedRetries++
                        publish(
                            "Will retry",
                            "The portal was not ready; retrying in a few seconds.",
                            Tone.WARN,
                        )
                        scheduleRetry()
                    } else {
                        wifiLoginState.pauseAutomaticLogin()
                        unexpectedRetries = 0
                        publish("Login paused", result.detail, Tone.ERROR)
                    }
                }
            }
        }
    }

    private fun scheduleRetry() {
        scope.launch {
            delay(LOGIN_RETRY_DELAY_MS)
            retryRequested = true
            checkNow.trySend(Unit)
        }
    }

    private fun publish(
        title: String,
        detail: String,
        tone: Tone,
        phase: Phase = phaseFor(title, tone),
    ) {
        val state = UiState(title, detail, tone, phase)
        KonnevaState.update(title, detail, tone, phase)
        notifications.update(state)
    }

    private fun phaseFor(title: String, tone: Tone): Phase {
        val text = title.lowercase()
        return when {
            "connected" in text -> Phase.CONNECTED
            "signing" in text || "checking" in text || "starting" in text ||
                "retry" in text -> Phase.BUSY
            "paused" in text -> Phase.LOCK
            "rejected" in text || "limit" in text || "blocked" in text ||
                "attention" in text || "no internet" in text -> Phase.ERROR
            "login required" in text || "different network" in text ||
                "wi-fi name" in text || "login" in text -> Phase.AUTH
            tone == Tone.ERROR -> Phase.ERROR
            else -> Phase.OFF
        }
    }

    private fun registerNetworkCallback() {
        val manager = getSystemService(ConnectivityManager::class.java)
        val callback = object : ConnectivityManager.NetworkCallback() {
            override fun onAvailable(network: Network) {
                checkNow.trySend(Unit)
            }

            override fun onLost(network: Network) {
                checkNow.trySend(Unit)
            }

            override fun onCapabilitiesChanged(
                network: Network,
                capabilities: NetworkCapabilities,
            ) {
                checkNow.trySend(Unit)
            }
        }
        manager.registerDefaultNetworkCallback(callback)
        networkCallback = callback
    }

    companion object {
        const val ACTION_LOGIN_NOW = "dev.konneva.android.LOGIN_NOW"
        const val ACTION_STOP = "dev.konneva.android.STOP"

        private const val CHECK_INTERVAL_MS = 300_000L
        private const val CHECK_MIN_INTERVAL_MS = 60_000L
        private const val PRESENCE_INTERVAL_MS = 300_000L
        private const val AUTO_LOGIN_DELAY_MIN_MS = 20_000L
        private const val AUTO_LOGIN_DELAY_MAX_MS = 30_000L
        private const val LOGIN_RETRY_DELAY_MS = 5_000L

        fun start(context: Context, action: String? = null) {
            val intent = Intent(context, KonnevaService::class.java)
            if (action != null) intent.action = action
            ContextCompat.startForegroundService(context, intent)
        }

        fun stop(context: Context) {
            context.stopService(Intent(context, KonnevaService::class.java))
        }
    }
}
