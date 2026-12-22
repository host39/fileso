package com.host39.fileso

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.net.wifi.WifiManager
import android.os.Build
import android.os.IBinder
import android.os.PowerManager
import androidx.core.app.NotificationCompat
import androidx.core.app.ServiceCompat

/** Without transfers, folders are shared. */
data class Work(val transfers: Int, val name: String, val percent: Int)

/**
 * Does nothing itself. While it runs, Android leaves the app alone, in which Rust copies files and
 * answers other devices.
 */
class BackgroundService : Service() {
    private val awake by lazy {
        getSystemService(PowerManager::class.java)
            .newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "fileso:transfers")
            .apply { setReferenceCounted(false) }
    }

    // The mode that replaces it ends when the screen turns off.
    @Suppress("DEPRECATION")
    private val wifi by lazy {
        getSystemService(WifiManager::class.java)
            .createWifiLock(WifiManager.WIFI_MODE_FULL_HIGH_PERF, "fileso:transfers")
            .apply { setReferenceCounted(false) }
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val type = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
            ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE
        } else {
            0
        }
        synchronized(Companion) {
            val now = work
            // Android insists on this, even when there is nothing left to do.
            ServiceCompat.startForeground(this, NOTIFICATION, notification(this, now), type)
            running = this
            if (now == null) stopSelf() else stayAwake(now)
        }
        return START_NOT_STICKY
    }

    /** Swiped away. What is unfinished goes on the next time the app opens. */
    override fun onTaskRemoved(rootIntent: Intent?) = stopSelf()

    override fun onDestroy() {
        synchronized(Companion) { if (running === this) running = null }
        awake.release()
        wifi.release()
    }

    /** Only for transfers: a request from another device wakes the phone by itself. */
    private fun stayAwake(work: Work) {
        if (work.transfers > 0) {
            awake.acquire(LONGEST_SILENCE_MS)
            wifi.acquire()
        } else {
            awake.release()
            wifi.release()
        }
    }

    companion object {
        private const val CHANNEL = "background"
        private const val NOTIFICATION = 1

        /** A transfer that moves reports more often. One that hangs may not empty the battery. */
        private const val LONGEST_SILENCE_MS = 10 * 60 * 1000L

        private var running: BackgroundService? = null
        private var work: Work? = null

        @Synchronized
        fun show(context: Context, next: Work) {
            work = next
            val service = running
            if (service == null) {
                context.startForegroundService(Intent(context, BackgroundService::class.java))
                return
            }
            service.stayAwake(next)
            context.getSystemService(NotificationManager::class.java)
                .notify(NOTIFICATION, notification(context, next))
        }

        @Synchronized
        fun stop(context: Context) {
            work = null
            // Stopping it before it called startForeground would crash the app.
            if (running != null) {
                context.stopService(Intent(context, BackgroundService::class.java))
                running = null
            }
        }

        private fun notification(context: Context, work: Work?): Notification {
            val name = context.getString(R.string.background_channel)
            context.getSystemService(NotificationManager::class.java).createNotificationChannel(
                NotificationChannel(CHANNEL, name, NotificationManager.IMPORTANCE_LOW)
            )
            val open = Intent(context, MainActivity::class.java)
            val builder = NotificationCompat.Builder(context, CHANNEL)
                .setSmallIcon(R.drawable.ic_launcher_foreground)
                .setContentIntent(
                    PendingIntent.getActivity(context, 0, open, PendingIntent.FLAG_IMMUTABLE)
                )
                .setOngoing(true)
                .setOnlyAlertOnce(true)
            if (work == null || work.transfers == 0) {
                builder.setContentTitle(context.getString(R.string.background_sharing))
            } else {
                val count = work.transfers
                val title = context.resources
                    .getQuantityString(R.plurals.background_transfers, count, count)
                builder.setContentTitle(title)
                    .setContentText(work.name)
                    .setProgress(100, work.percent, work.name.isEmpty())
            }
            return builder.build()
        }
    }
}
