package com.dongjay.meb

import android.content.Context
import android.media.AudioAttributes
import android.media.MediaPlayer
import android.media.SoundPool
import android.os.Handler
import android.os.HandlerThread
import android.os.VibrationEffect
import android.os.Vibrator

/** Sound and vibration, on a thread of their own so that they never cost a frame. */
class Sound(private val context: Context) {
    // the order of Sfx, Mood and Haptic in crates/app/src/out.rs
    private val effects = listOf("click", "draw", "play", "summon", "spell", "whoosh", "hit", "bigHit", "block", "heal", "death", "buff",
        "fire", "shadow", "arrow", "horn", "corruption", "victory", "defeat", "page")
    private val songs = listOf("music_calm" to 0.85f, "music_battle" to 0.7f)
    private val taps = listOf(VibrationEffect.EFFECT_TICK, VibrationEffect.EFFECT_CLICK, VibrationEffect.EFFECT_HEAVY_CLICK, VibrationEffect.EFFECT_DOUBLE_CLICK, VibrationEffect.EFFECT_HEAVY_CLICK)

    private val thread = HandlerThread("sound").apply { start() }
    private val handler = Handler(thread.looper)
    private val attributes = AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_GAME).setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION).build()
    private val pool = SoundPool.Builder().setMaxStreams(12).setAudioAttributes(attributes).build()
    @Suppress("DEPRECATION")
    private val vibrator = context.getSystemService(Context.VIBRATOR_SERVICE) as? Vibrator
    private var ids = emptyList<Int>()
    private var music: MediaPlayer? = null
    private var mood = -1
    private var active = true

    init { handler.post { ids = effects.map { n -> context.assets.openFd("$n.wav").use { pool.load(it, 1) } } } }

    /** A request as packed by Native.poll. */
    fun play(o: Int) {
        val (kind, which, volume) = Triple(o shr 24, o shr 16 and 0xff, (o and 0xffff) / 1000f)
        handler.post {
            when (kind) {
                0 -> if (active) ids.getOrNull(which)?.let { pool.play(it, volume, volume, 1, 0, 1f) }
                1 -> taps.getOrNull(which)?.let { vibrator?.vibrate(VibrationEffect.createPredefined(it)) }
                2 -> song(which)
            }
        }
    }

    private fun song(m: Int) {
        if (m == mood) return
        mood = m
        music?.release()
        music = null
        val (file, volume) = songs.getOrNull(m) ?: return // the last mood is silence
        music = MediaPlayer().apply {
            setAudioAttributes(attributes)
            context.assets.openFd("$file.wav").use { setDataSource(it) }
            isLooping = true
            setVolume(volume, volume)
            prepare()
            if (active) start()
        }
    }

    fun pause() { handler.post { active = false; pool.autoPause(); music?.pause() } }
    fun resume() { handler.post { active = true; pool.autoResume(); music?.start() } }
    fun release() { handler.post { music?.release(); pool.release(); thread.quitSafely() } }
}
