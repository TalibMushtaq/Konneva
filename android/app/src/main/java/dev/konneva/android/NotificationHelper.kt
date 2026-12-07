package dev.konneva.android

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import androidx.core.app.NotificationCompat

class NotificationHelper(private val context: Context) {
    private val manager = context.getSystemService(NotificationManager::class.java)

    init {
        val channel = NotificationChannel(
            CHANNEL_ID,
            context.getString(R.string.notification_channel),
            NotificationManager.IMPORTANCE_LOW,
        ).apply {
            description = context.getString(R.string.notification_channel_desc)
            setShowBadge(false)
            enableVibration(false)
            setSound(null, null)
            lockscreenVisibility = Notification.VISIBILITY_PRIVATE
        }
        manager.createNotificationChannel(channel)
    }

    fun build(state: UiState): Notification {
        val openIntent = PendingIntent.getActivity(
            context,
            1,
            Intent(context, MainActivity::class.java),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
        val loginIntent = PendingIntent.getService(
            context,
            2,
            Intent(context, KonnevaService::class.java).setAction(KonnevaService.ACTION_LOGIN_NOW),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )

        return NotificationCompat.Builder(context, CHANNEL_ID)
            .setSmallIcon(R.drawable.ic_stat_konneva)
            .setContentTitle("Konneva · ${state.title}")
            .setContentText(state.detail)
            .setStyle(NotificationCompat.BigTextStyle().bigText(state.detail))
            .setContentIntent(openIntent)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .setSilent(true)
            .setShowWhen(false)
            .setCategory(NotificationCompat.CATEGORY_SERVICE)
            .setPriority(NotificationCompat.PRIORITY_LOW)
            .setForegroundServiceBehavior(NotificationCompat.FOREGROUND_SERVICE_IMMEDIATE)
            .addAction(R.drawable.ic_stat_konneva, context.getString(R.string.action_log_in), loginIntent)
            .addAction(R.drawable.ic_stat_konneva, context.getString(R.string.action_open), openIntent)
            .build()
    }

    fun update(state: UiState) {
        manager.notify(NOTIFICATION_ID, build(state))
    }

    companion object {
        const val CHANNEL_ID = "konneva-monitoring"
        const val NOTIFICATION_ID = 0x4B4E
    }
}
