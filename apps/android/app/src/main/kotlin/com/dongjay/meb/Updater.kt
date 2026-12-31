package com.dongjay.meb

import android.app.Activity
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.ApplicationInfo
import android.content.pm.PackageInstaller
import android.os.Build
import android.util.Log
import java.net.HttpURLConnection
import java.net.URL
import kotlin.concurrent.thread

/**
 * Fetches a new version and hands it to Android, which installs it only if it is signed with the same key as this one.
 * Debug builds can try it from a computer: `--es news http://10.0.2.2:8000` reads latest.json and app.apk there.
 */
class Updater(private val activity: Activity, private val news: (ByteArray) -> Unit, private val progress: (Int) -> Unit) {
    private val action = "${activity.packageName}.UPDATE"
    private val trial = activity.intent.getStringExtra("news")?.takeIf { activity.applicationInfo.flags and ApplicationInfo.FLAG_DEBUGGABLE != 0 }
    /** The session holding a complete download. */
    @Volatile private var ready = -1
    private val installer = activity.packageManager.packageInstaller

    private val result = object : BroadcastReceiver() {
        override fun onReceive(context: Context, i: Intent) {
            when (val status = i.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE)) {
                PackageInstaller.STATUS_PENDING_USER_ACTION -> @Suppress("DEPRECATION") i.getParcelableExtra<Intent>(Intent.EXTRA_INTENT)?.let(activity::startActivity)
                PackageInstaller.STATUS_SUCCESS -> Unit
                else -> { Log.w("meb", "update: $status ${i.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE)}"); progress(-1) }
            }
        }
    }

    init {
        if (Build.VERSION.SDK_INT >= 33) activity.registerReceiver(result, IntentFilter(action), Context.RECEIVER_NOT_EXPORTED)
        else @Suppress("UnspecifiedRegisterReceiverFlag") activity.registerReceiver(result, IntentFilter(action))
    }
    fun close() = activity.unregisterReceiver(result)

    private fun open(url: String) = (URL(url).openConnection() as HttpURLConnection).apply { connectTimeout = 10_000; readTimeout = 20_000 }

    /** Without a network nothing happens. */
    fun look() = thread {
        try { news(open(trial?.let { "$it/latest.json" } ?: "https://api.github.com/repos/dongjay00/middle-earth-battle/releases/latest").inputStream.use { it.readBytes() }) }
        catch (e: Exception) { Log.i("meb", "no news: $e") }
    }

    fun fetch(url: String) = thread {
        var id = -1
        try {
            val from = open(trial?.let { "$it/app.apk" } ?: url)
            val size = from.contentLengthLong
            val params = PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL).apply {
                setAppPackageName(activity.packageName)
                if (Build.VERSION.SDK_INT >= 31) setRequireUserAction(PackageInstaller.SessionParams.USER_ACTION_NOT_REQUIRED)
            }
            id = installer.createSession(params)
            installer.openSession(id).use { session ->
                session.openWrite("app", 0, size).use { to ->
                    from.inputStream.use { input ->
                        val buf = ByteArray(1 shl 16)
                        var (done, told) = 0L to -1
                        while (true) {
                            val n = input.read(buf)
                            if (n < 0) break
                            to.write(buf, 0, n)
                            done += n
                            val percent = if (size > 0) (done * 99 / size).toInt() else 0
                            if (percent != told) { told = percent; progress(percent) }
                        }
                        if (size > 0 && done != size) throw java.io.IOException("$done of $size bytes")
                    }
                    session.fsync(to)
                }
            }
            ready = id
            progress(100)
        } catch (e: Exception) { fail(id, e) }
    }

    fun install() = thread {
        val id = ready
        try {
            installer.openSession(id).use { session ->
                val mutable = if (Build.VERSION.SDK_INT >= 31) PendingIntent.FLAG_MUTABLE else 0
                session.commit(PendingIntent.getBroadcast(activity, id, Intent(action).setPackage(activity.packageName), PendingIntent.FLAG_UPDATE_CURRENT or mutable).intentSender)
            }
        } catch (e: Exception) { fail(id, e) }
    }

    private fun fail(id: Int, e: Exception) {
        Log.w("meb", "update", e)
        if (id >= 0) try { installer.abandonSession(id) } catch (_: Exception) {}
        progress(-1)
    }
}
