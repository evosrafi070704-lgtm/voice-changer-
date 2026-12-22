package com.rafidev.voicechanger.audio

/**
 * JNI wrapper around the Rust DSP core.
 *
 * process() currently bridges mono FloatArray blocks and therefore copies each block.
 * Stage 4 will connect this to the Android audio callback and replace this bridge with
 * a direct-buffer path to reduce callback overhead.
 */
class NativeVoiceEngine(sampleRate: Int = 48_000) : AutoCloseable {
    private var handle: Long = nativeCreate(sampleRate.toFloat())

    @Synchronized
    fun setParameters(
        pitchSemitones: Float = 0f,
        inputGain: Float = 1f,
        outputGain: Float = 1f,
        lowpassHz: Float = 18_000f,
        noiseGate: Float = 0f,
        eqLowDb: Float = 0f,
        eqMidDb: Float = 0f,
        eqHighDb: Float = 0f,
        echoMix: Float = 0f,
        echoMs: Float = 120f,
        reverbMix: Float = 0f,
        spectralTiltDb: Float = 0f
    ): Boolean {
        checkOpen()
        return nativeSetParameters(handle, pitchSemitones, inputGain, outputGain, lowpassHz,
            noiseGate, eqLowDb, eqMidDb, eqHighDb, echoMix, echoMs, reverbMix, spectralTiltDb) == 0
    }

    /** Processes mono PCM samples in-place. Do not call concurrently with close(). */
    @Synchronized
    fun process(samples: FloatArray): Boolean {
        checkOpen()
        return nativeProcess(handle, samples) == 0
    }

    @Synchronized
    fun reset(): Boolean {
        checkOpen()
        return nativeReset(handle) == 0
    }

    @Synchronized
    override fun close() {
        if (handle != 0L) {
            nativeDestroy(handle)
            handle = 0L
        }
    }

    private fun checkOpen() {
        check(handle != 0L) { "Native audio engine is closed" }
    }

    private external fun nativeSetParameters(
        handle: Long, pitch: Float, inputGain: Float, outputGain: Float, lowpass: Float,
        gate: Float, eqLow: Float, eqMid: Float, eqHigh: Float,
        echoMix: Float, echoMs: Float, reverbMix: Float, tilt: Float
    ): Int

    private external fun nativeProcess(handle: Long, samples: FloatArray): Int
    private external fun nativeReset(handle: Long): Int
    private external fun nativeDestroy(handle: Long)

    companion object {
        init { System.loadLibrary("rafi_voice_engine") }
        @JvmStatic private external fun nativeCreate(sampleRate: Float): Long
    }
}
