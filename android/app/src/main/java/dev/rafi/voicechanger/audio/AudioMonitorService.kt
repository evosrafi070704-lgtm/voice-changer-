package com.rafidev.voicechanger.audio

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.Service
import android.content.Context
import android.content.Intent
import android.media.AudioAttributes
import android.media.AudioFormat
import android.media.AudioRecord
import android.media.AudioTrack
import android.media.MediaRecorder
import android.os.Build
import android.os.IBinder
import android.os.Process
import android.util.Log
import java.util.concurrent.atomic.AtomicBoolean

/**
 * Local microphone -> Rust DSP -> local output monitoring.
 * This does not replace/inject the microphone stream of other apps.
 */
class AudioMonitorService : Service() {
    private val running = AtomicBoolean(false)
    @Volatile private var worker: Thread? = null
    @Volatile private var recorder: AudioRecord? = null
    @Volatile private var player: AudioTrack? = null
    @Volatile private var engine: NativeVoiceEngine? = null

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onCreate() {
        super.onCreate()
        createNotificationChannel()
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        try {
            startForeground(NOTIFICATION_ID, buildNotification())
            if (running.compareAndSet(false, true)) startAudioLoop()
        } catch (t: Throwable) {
            Log.e(TAG, "Unable to start microphone monitoring", t)
            stopAudioLoop()
            stopForeground(STOP_FOREGROUND_REMOVE)
            stopSelf()
        }
        return START_NOT_STICKY
    }

    private fun startAudioLoop() {
        worker = Thread({
            Process.setThreadPriority(Process.THREAD_PRIORITY_AUDIO)
            val sampleRate = 48_000
            val minIn = AudioRecord.getMinBufferSize(
                sampleRate, AudioFormat.CHANNEL_IN_MONO, AudioFormat.ENCODING_PCM_FLOAT
            )
            val minOut = AudioTrack.getMinBufferSize(
                sampleRate, AudioFormat.CHANNEL_OUT_MONO, AudioFormat.ENCODING_PCM_FLOAT
            )
            if (minIn <= 0 || minOut <= 0) throw IllegalStateException("Audio device does not support 48 kHz float PCM")
            val formatIn = AudioFormat.Builder()
                .setSampleRate(sampleRate)
                .setEncoding(AudioFormat.ENCODING_PCM_FLOAT)
                .setChannelMask(AudioFormat.CHANNEL_IN_MONO)
                .build()
            val formatOut = AudioFormat.Builder()
                .setSampleRate(sampleRate)
                .setEncoding(AudioFormat.ENCODING_PCM_FLOAT)
                .setChannelMask(AudioFormat.CHANNEL_OUT_MONO)
                .build()
            val input = AudioRecord.Builder()
                .setAudioSource(MediaRecorder.AudioSource.VOICE_RECOGNITION)
                .setAudioFormat(formatIn)
                .setBufferSizeInBytes(maxOf(minIn * 2, 8192))
                .build()
            val output = AudioTrack.Builder()
                .setAudioAttributes(AudioAttributes.Builder()
                    .setUsage(AudioAttributes.USAGE_VOICE_COMMUNICATION)
                    .setContentType(AudioAttributes.CONTENT_TYPE_SPEECH)
                    .build())
                .setAudioFormat(formatOut)
                .setTransferMode(AudioTrack.MODE_STREAM)
                .setBufferSizeInBytes(maxOf(minOut * 2, 8192))
                .build()
            if (input.state != AudioRecord.STATE_INITIALIZED || output.state != AudioTrack.STATE_INITIALIZED) {
                input.release(); output.release()
                throw IllegalStateException("Could not initialize audio input/output")
            }
            recorder = input
            player = output
            val dsp = NativeVoiceEngine(sampleRate)
            engine = dsp
            val block = FloatArray(480)
            input.startRecording()
            output.play()
            while (running.get()) {
                val count = input.read(block, 0, block.size, AudioRecord.READ_BLOCKING)
                if (count < 0) throw IllegalStateException("AudioRecord read failed: $count")
                if (count == 0) continue
                if (count != block.size) {
                    val partial = block.copyOf(count)
                    dsp.process(partial)
                    output.write(partial, 0, count, AudioTrack.WRITE_BLOCKING)
                } else {
                    dsp.process(block)
                    output.write(block, 0, count, AudioTrack.WRITE_BLOCKING)
                }
            }
            input.stop()
            output.pause()
            output.flush()
            input.release()
            output.release()
            dsp.close()
            recorder = null; player = null; engine = null
            stopSelf()
        }, "RafiAudioDSP").also { it.start() }
    }

    private fun stopAudioLoop() {
        running.set(false)
        try { recorder?.stop() } catch (_: Throwable) {}
        try { player?.pause() } catch (_: Throwable) {}
        worker?.interrupt()
        worker = null
        try { engine?.close() } catch (_: Throwable) {}
        engine = null
        recorder = null
        player = null
    }

    override fun onDestroy() {
        stopAudioLoop()
        stopForeground(STOP_FOREGROUND_REMOVE)
        super.onDestroy()
    }

    private fun createNotificationChannel() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            val channel = NotificationChannel(CHANNEL_ID, "Voice monitoring", NotificationManager.IMPORTANCE_LOW)
            getSystemService(NotificationManager::class.java).createNotificationChannel(channel)
        }
    }

    private fun buildNotification(): Notification {
        val builder = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            Notification.Builder(this, CHANNEL_ID)
        } else {
            @Suppress("DEPRECATION") Notification.Builder(this)
        }
        return builder.setContentTitle("RAFI DEV Voice Changer")
            .setContentText("Microphone monitoring is active")
            .setSmallIcon(android.R.drawable.ic_btn_speak_now)
            .setOngoing(true)
            .build()
    }

    companion object {
        private const val TAG = "RafiAudioService"
        private const val CHANNEL_ID = "rafi_voice_monitor"
        private const val NOTIFICATION_ID = 4102
    }
}
