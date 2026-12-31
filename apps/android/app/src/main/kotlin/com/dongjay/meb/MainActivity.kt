package com.dongjay.meb

import android.app.Activity
import android.app.AlertDialog
import android.content.ActivityNotFoundException
import android.content.Intent
import android.database.sqlite.SQLiteDatabase
import android.database.sqlite.SQLiteException
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.HandlerThread
import android.util.Log
import android.view.Choreographer
import android.view.MotionEvent
import android.view.Surface
import android.view.SurfaceHolder
import android.view.SurfaceView
import android.view.View
import android.view.WindowManager
import android.view.inputmethod.EditorInfo
import android.widget.EditText
import android.window.OnBackInvokedDispatcher
import java.util.concurrent.CountDownLatch

/** The Rust side (crates/shell/src/android.rs). Call only from the render thread. */
object Native {
    init { System.loadLibrary("meb_shell") }
    @JvmStatic external fun create(surface: Surface, w: Int, h: Int, left: Float, right: Float, saved: ByteArray, begin: ByteArray, seed: Int): Long
    @JvmStatic external fun attach(p: Long, surface: Surface, w: Int, h: Int, left: Float, right: Float): Boolean
    @JvmStatic external fun detach(p: Long)
    @JvmStatic external fun frame(p: Long)
    @JvmStatic external fun pointer(p: Long, kind: Int, x: Float, y: Float)
    @JvmStatic external fun back(p: Long)
    @JvmStatic external fun poll(p: Long): Int
    @JvmStatic external fun text(p: Long): ByteArray
    @JvmStatic external fun answer(p: Long, text: ByteArray)
    @JvmStatic external fun news(p: Long, feed: ByteArray)
    @JvmStatic external fun progress(p: Long, percent: Int)
    @JvmStatic external fun report(p: Long): String
    @JvmStatic external fun destroy(p: Long)
}

/** A thin shell: it owns the surface, the frame clock, touch and sound. Everything on screen is drawn by Rust. */
class MainActivity : Activity(), SurfaceHolder.Callback, Choreographer.FrameCallback {
    private val thread = HandlerThread("render").apply { start() }
    private val render = Handler(thread.looper)
    private lateinit var view: SurfaceView
    private lateinit var sound: Sound
    private lateinit var updater: Updater
    private val saved by lazy { getSharedPreferences("meb", MODE_PRIVATE) }
    // used on the render thread only
    private var native = 0L
    private var shown = false
    private var frames = 0

    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        sound = Sound(this)
        updater = Updater(this, { n -> render.post { if (native != 0L) Native.news(native, n) } }, { n -> render.post { if (native != 0L) Native.progress(native, n) } })
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        window.attributes = window.attributes.apply {
            layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES
        }
        view = SurfaceView(this)
        @Suppress("DEPRECATION")
        view.systemUiVisibility = View.SYSTEM_UI_FLAG_HIDE_NAVIGATION or View.SYSTEM_UI_FLAG_FULLSCREEN or
            View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY or View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION or View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
        view.holder.addCallback(this)
        view.setOnTouchListener { _, e ->
            // the first finger plays; others are ignored
            val kind = when (e.actionMasked) {
                MotionEvent.ACTION_DOWN -> 0
                MotionEvent.ACTION_MOVE -> 1
                MotionEvent.ACTION_UP -> 2
                MotionEvent.ACTION_CANCEL -> 3
                else -> -1
            }
            val (x, y) = e.x to e.y
            if (kind >= 0) render.post { if (native != 0L) Native.pointer(native, kind, x, y) }
            true
        }
        setContentView(view)
        if (Build.VERSION.SDK_INT >= 33) onBackInvokedDispatcher.registerOnBackInvokedCallback(OnBackInvokedDispatcher.PRIORITY_DEFAULT) { back() }
    }

    private fun back() { render.post { if (native != 0L) Native.back(native) } }
    @Deprecated("for Android 12 and older")
    override fun onBackPressed() = back()

    override fun onResume() { super.onResume(); sound.resume() }
    override fun onPause() { super.onPause(); sound.pause() }

    override fun surfaceCreated(holder: SurfaceHolder) = Unit

    override fun surfaceChanged(holder: SurfaceHolder, format: Int, w: Int, h: Int) {
        val surface = holder.surface
        val cutout = view.rootWindowInsets?.displayCutout
        val (left, right) = (cutout?.safeInsetLeft ?: 0).toFloat() to (cutout?.safeInsetRight ?: 0).toFloat()
        // for trying things out: adb shell am start -n …/.MainActivity --es begin decks
        val begin = (intent.getStringExtra("begin") ?: "").toByteArray()
        // ask for the panel's fastest mode; phones default many apps to 60 Hz
        if (Build.VERSION.SDK_INT >= 30) surface.setFrameRate(120f, Surface.FRAME_RATE_COMPATIBILITY_DEFAULT)
        render.post {
            hide()
            if (native != 0L && !Native.attach(native, surface, w, h, left, right)) { Native.destroy(native); native = 0L }
            val fresh = native == 0L
            if (fresh) native = Native.create(surface, w, h, left, right, (saved.getString("data", null) ?: old()).toByteArray(), begin, System.nanoTime().toInt())
            if (native == 0L) { Log.e("meb", "no GPU device"); return@post }
            if (fresh) updater.look()
            shown = true
            Choreographer.getInstance().postFrameCallback(this)
        }
    }

    /** The surface is gone once this returns, so wait for the render thread to let go of it. The battle is kept. */
    override fun surfaceDestroyed(holder: SurfaceHolder) = onRender { hide() }

    private fun onRender(f: () -> Unit) {
        val done = CountDownLatch(1)
        if (render.post { f(); done.countDown() }) done.await()
    }

    private fun hide() {
        if (!shown) return
        shown = false
        Choreographer.getInstance().removeFrameCallback(this)
        Native.detach(native)
    }

    override fun doFrame(t: Long) {
        if (!shown) return
        Choreographer.getInstance().postFrameCallback(this)
        Native.frame(native)
        while (true) { val o = Native.poll(native); if (o < 0) break; if (o shr 24 < 3) sound.play(o) else carryOut(o shr 24, String(Native.text(native))) }
        if (++frames % 600 == 0) Log.i("meb", Native.report(native))
    }

    private fun carryOut(kind: Int, text: String) {
        if (kind == 3) saved.edit().putString("data", text).apply()
        else runOnUiThread {
            when (kind) {
                4 -> try { startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(text))) } catch (e: ActivityNotFoundException) { Log.w("meb", e) }
                5 -> ask(text)
                6 -> moveTaskToBack(true)
                7 -> updater.fetch(text)
                8 -> updater.install()
            }
        }
    }

    /** What the 1.x app kept (React Native's AsyncStorage), if this is an update of it. It stays where it is. */
    private fun old(): String {
        val file = getDatabasePath("RKStorage")
        if (!file.exists()) return ""
        return try {
            SQLiteDatabase.openDatabase(file.path, null, SQLiteDatabase.OPEN_READWRITE).use { db ->
                db.rawQuery("SELECT value FROM catalystLocalStorage WHERE key = 'meb.data.v1'", null).use { if (it.moveToFirst()) it.getString(0) ?: "" else "" }
            }
        } catch (e: SQLiteException) { Log.w("meb", e); "" }
    }

    private fun ask(old: String) {
        val field = EditText(this).apply { setText(old); setSingleLine(); selectAll(); imeOptions = EditorInfo.IME_FLAG_NO_EXTRACT_UI }
        AlertDialog.Builder(this).setTitle("덱 이름").setView(field)
            .setNegativeButton("취소", null)
            .setPositiveButton("확인") { _, _ -> val name = field.text.toString().toByteArray(); render.post { if (native != 0L) Native.answer(native, name) } }
            .show()
    }

    override fun onDestroy() {
        super.onDestroy()
        onRender { hide(); if (native != 0L) Native.destroy(native); native = 0L }
        thread.quitSafely()
        updater.close()
        sound.release()
    }
}
