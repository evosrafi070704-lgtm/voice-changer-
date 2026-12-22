package com.rafidev.voicechanger.audio

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.Service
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

/** Local microphone -> Rust DSP -> local output. Does not inject audio into other apps. */
class AudioMonitorService : Service() {
    private val running = AtomicBoolean(false)
    @Volatile private var worker: Thread? = null
    @Volatile private var recorder: AudioRecord? = null
    @Volatile private var player: AudioTrack? = null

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
            running.set(false)
            stopForeground(STOP_FOREGROUND_REMOVE)
            stopSelf()
        }
        return START_NOT_STICKY
    }

    private fun startAudioLoop() {
        worker = Thread({
            var input: AudioRecord? = null
            var output: AudioTrack? = null
            var dsp: NativeVoiceEngine? = null
            try {
                Process.setThreadPriority(Process.THREAD_PRIORITY_AUDIO)
                val sampleRate = 48_000
                val minIn = AudioRecord.getMinBufferSize(
                    sampleRate, AudioFormat.CHANNEL_IN_MONO, AudioFormat.ENCODING_PCM_FLOAT
                )
                val minOut = AudioTrack.getMinBufferSize(
                    sampleRate, AudioFormat.CHANNEL_OUT_MONO, AudioFormat.ENCODING_PCM_FLOAT
                )
                check(minIn > 0 && minOut > 0) { "48 kHz float PCM is not supported by this audio device" }
                val formatIn = AudioFormat.Builder()
                    .setSampleRate(sampleRate).setEncoding(AudioFormat.ENCODING_PCM_FLOAT)
                    .setChannelMask(AudioFormat.CHANNEL_IN_MONO).build()
                val formatOut = AudioFormat.Builder()
                    .setSampleRate(sampleRate).setEncoding(AudioFormat.ENCODING_PCM_FLOAT)
                    .setChannelMask(AudioFormat.CHANNEL_OUT_MONO).build()
                input = AudioRecord.Builder()
                    .setAudioSource(MediaRecorder.AudioSource.VOICE_RECOGNITION)
                    .setAudioFormat(formatIn).setBufferSizeInBytes(maxOf(minIn * 2, 8192)).build()
                output = AudioTrack.Builder()
                    .setAudioAttributes(AudioAttributes.Builder()
                        .setUsage(AudioAttributes.USAGE_VOICE_COMMUNICATION)
                        .setContentType(AudioAttributes.CONTENT_TYPE_SPEECH).build())
                    .setAudioFormat(formatOut).setTransferMode(AudioTrack.MODE_STREAM)
                    .setBufferSizeInBytes(maxOf(minOut * 2, 8192)).build()
                check(input.state == AudioRecord.STATE_INITIALIZED) { "Microphone initialization failed" }
                check(output.state == AudioTrack.STATE_INITIALIZED) { "Audio output initialization failed" }
                recorder = input
                player = output
                dsp = NativeVoiceEngine(sampleRate)
                input.startRecording()
                output.play()
                val block = FloatArray(480)
                while (running.get() && !Thread.currentThread().isInterrupted) {
                    val count = input.read(block, 0, block.size, AudioRecord.READ_BLOCKING)
                    if (count < 0) {
                        if (!running.get()) break
                        throw IllegalStateException("AudioRecord read failed: $count")
                    }
                    if (count == 0) continue
                    if (count == block.size) {
                        dsp.process(block)
                        output.write(block, 0, count, AudioTrack.WRITE_BLOCKING)
                    } else {
                        val partial = block.copyOf(count)
                        dsp.process(partial)
                        output.write(partial, 0, count, AudioTrack.WRITE_BLOCKING)
                    }
                }
            } catch (t: Throwable) {
                if (running.get()) Log.e(TAG, "Audio processing stopped unexpectedly", t)
            } finally {
                running.set(false)
                try { if (input?.recordingState == AudioRecord.RECORDSTATE_RECORDING) input.stop() } catch (_: Throwable) {}
                try { output?.pause(); output?.flush() } catch (_: Throwable) {}
                try { input?.release() } catch (_: Throwable) {}
                try { output?.release() } catch (_: Throwable) {}
                try { dsp?.close() } catch (_: Throwable) {}
                recorder = null
                player = null
                stopSelf()
            }
        }, "RafiAudioDSP").also { it.start() }
    }

    private fun stopAudioLoop() {
        running.set(false)
        // The worker owns and releases the native engine and audio objects in finally.
        try { recorder?.stop() } catch (_: Throwable) {}
        try { player?.pause() } catch (_: Throwable) {}
        worker?.interrupt()
        worker = null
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
            .setOngoing(true).build()
    }

    companion object {
        private const val TAG = "RafiAudioService"
        private const val CHANNEL_ID = "rafi_voice_monitor"
        private const val NOTIFICATION_ID = 4102
    }
}
