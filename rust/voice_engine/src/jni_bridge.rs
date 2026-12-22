//! JNI boundary for Android. Handles are owned Rust VoiceEngine pointers.
//! The Kotlin wrapper serializes calls and must stop processing before close().
use crate::{EngineConfig, VoiceEngine};
use jni::objects::{JClass, JFloatArray};
use jni::sys::{jfloat, jint, jlong};
use jni::JNIEnv;
use std::panic::{catch_unwind, AssertUnwindSafe};

fn engine_mut(handle: jlong) -> Option<&'static mut VoiceEngine> {
    if handle == 0 { return None; }
    // SAFETY: handles are created by nativeCreate and freed exactly once by nativeDestroy.
    // Kotlin synchronizes access and prevents close while a process call is active.
    Some(unsafe { &mut *(handle as *mut VoiceEngine) })
}

#[no_mangle]
pub extern "system" fn Java_com_rafidev_voicechanger_audio_NativeVoiceEngine_nativeCreate(
    _env: JNIEnv, _class: JClass, sample_rate: jfloat,
) -> jlong {
    catch_unwind(|| {
        let config = EngineConfig { sample_rate: sample_rate.clamp(8_000.0, 192_000.0), ..Default::default() };
        Box::into_raw(Box::new(VoiceEngine::new(config))) as jlong
    }).unwrap_or(0)
}

#[no_mangle]
pub extern "system" fn Java_com_rafidev_voicechanger_audio_NativeVoiceEngine_nativeSetParameters(
    _env: JNIEnv, _class: JClass, handle: jlong,
    pitch: jfloat, input_gain: jfloat, output_gain: jfloat, lowpass: jfloat,
    gate: jfloat, eq_low: jfloat, eq_mid: jfloat, eq_high: jfloat,
    echo_mix: jfloat, echo_ms: jfloat, reverb_mix: jfloat, tilt: jfloat,
) -> jint {
    catch_unwind(AssertUnwindSafe(|| {
        let Some(engine) = engine_mut(handle) else { return -1; };
        let mut c = engine.config();
        c.pitch_semitones = pitch; c.input_gain = input_gain; c.output_gain = output_gain;
        c.lowpass_hz = lowpass; c.noise_gate_threshold = gate;
        c.eq_low_db = eq_low; c.eq_mid_db = eq_mid; c.eq_high_db = eq_high;
        c.delay_mix = echo_mix; c.delay_ms = echo_ms; c.reverb_mix = reverb_mix;
        c.spectral_tilt_db = tilt;
        engine.set_config(c);
        0
    })).unwrap_or(-2)
}

#[no_mangle]
pub extern "system" fn Java_com_rafidev_voicechanger_audio_NativeVoiceEngine_nativeProcess(
    mut env: JNIEnv, _class: JClass, handle: jlong, samples: JFloatArray,
) -> jint {
    catch_unwind(AssertUnwindSafe(|| {
        let Some(engine) = engine_mut(handle) else { return -1; };
        let Ok(length) = env.get_array_length(&samples) else { return -3; };
        if length == 0 { return 0; }
        let mut block = vec![0.0_f32; length as usize];
        if env.get_float_array_region(&samples, 0, &mut block).is_err() { return -3; }
        engine.process(&mut block);
        if env.set_float_array_region(&samples, 0, &block).is_err() { return -3; }
        0
    })).unwrap_or(-2)
}

#[no_mangle]
pub extern "system" fn Java_com_rafidev_voicechanger_audio_NativeVoiceEngine_nativeReset(
    _env: JNIEnv, _class: JClass, handle: jlong,
) -> jint {
    catch_unwind(AssertUnwindSafe(|| {
        let Some(engine) = engine_mut(handle) else { return -1; };
        engine.reset(); 0
    })).unwrap_or(-2)
}

#[no_mangle]
pub extern "system" fn Java_com_rafidev_voicechanger_audio_NativeVoiceEngine_nativeDestroy(
    _env: JNIEnv, _class: JClass, handle: jlong,
) {
    if handle != 0 {
        let _ = catch_unwind(AssertUnwindSafe(|| {
            // SAFETY: caller transfers the unique pointer created by nativeCreate.
            unsafe { drop(Box::from_raw(handle as *mut VoiceEngine)); }
        }));
    }
}
