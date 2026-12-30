package com.dongjay.meb

import android.app.Activity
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
import java.util.concurrent.CountDownLatch

/** The Rust side (crates/spike/src/android.rs). Call only from the render thread. */
object Native {
    init { System.loadLibrary("meb_spike") }
    @JvmStatic external fun create(surface: Surface, w: Int, h: Int): Long
    @JvmStatic external fun frame(p: Long)
    @JvmStatic external fun pointer(p: Long, kind: Int, x: Float, y: Float)
    @JvmStatic external fun report(p: Long): String
    @JvmStatic external fun destroy(p: Long)
}

/** A thin shell: it owns the surface, the frame clock and touch. Everything on screen is drawn by Rust. */
class MainActivity : Activity(), SurfaceHolder.Callback, Choreographer.FrameCallback {
    private val thread = HandlerThread("render").apply { start() }
    private val render = Handler(thread.looper)
    private var native = 0L
    private var frames = 0

    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        window.attributes = window.attributes.apply {
            layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES
        }
        val view = SurfaceView(this)
        @Suppress("DEPRECATION")
        view.systemUiVisibility = View.SYSTEM_UI_FLAG_HIDE_NAVIGATION or View.SYSTEM_UI_FLAG_FULLSCREEN or
            View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY or View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION or View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
        view.holder.addCallback(this)
        view.setOnTouchListener { _, e ->
            val kind = when (e.actionMasked) {
                MotionEvent.ACTION_DOWN -> 0
                MotionEvent.ACTION_MOVE -> 1
                MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> 2
                else -> -1
            }
            val (x, y) = e.x to e.y
            if (kind >= 0) render.post { if (native != 0L) Native.pointer(native, kind, x, y) }
            true
        }
        setContentView(view)
    }

    override fun surfaceCreated(holder: SurfaceHolder) = Unit

    override fun surfaceChanged(holder: SurfaceHolder, format: Int, w: Int, h: Int) {
        val surface = holder.surface
        // ask for the panel's fastest mode; phones default many apps to 60 Hz
        if (Build.VERSION.SDK_INT >= 30) surface.setFrameRate(120f, Surface.FRAME_RATE_COMPATIBILITY_DEFAULT)
        render.post {
            release()
            native = Native.create(surface, w, h)
            if (native == 0L) Log.e("meb", "no GPU device") else Choreographer.getInstance().postFrameCallback(this)
        }
    }

    /** The surface is gone once this returns, so wait for the render thread to let go of it. */
    override fun surfaceDestroyed(holder: SurfaceHolder) {
        val done = CountDownLatch(1)
        render.post { release(); done.countDown() }
        done.await()
    }

    private fun release() {
        if (native == 0L) return
        Choreographer.getInstance().removeFrameCallback(this)
        Native.destroy(native)
        native = 0L
    }

    override fun doFrame(t: Long) {
        if (native == 0L) return
        Choreographer.getInstance().postFrameCallback(this)
        Native.frame(native)
        if (++frames % 600 == 0) Log.i("meb", Native.report(native))
    }

    override fun onDestroy() { super.onDestroy(); thread.quitSafely() }
}
