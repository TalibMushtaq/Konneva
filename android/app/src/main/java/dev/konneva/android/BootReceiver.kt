package dev.konneva.android

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.util.Log

/**
 * Starts the foreground monitor after boot only when the user enabled both
 * "monitor" and "start on boot". The service itself is idempotent.
 */
class BootReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        if (intent.action != Intent.ACTION_BOOT_COMPLETED) return

        val settings = SettingsStore(context).load()
        if (!settings.monitoring || !settings.startOnBoot) return

        try {
            KonnevaService.start(context)
        } catch (error: Exception) {
            // Android 12+ can refuse a background foreground-service start.
            Log.w("Konneva", "Could not start monitoring after boot", error)
        }
    }
}
