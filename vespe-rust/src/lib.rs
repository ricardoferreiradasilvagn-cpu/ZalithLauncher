use jni::objects::{JClass, JString};
use jni::sys::{jfloat, jint, jstring};
use jni::JNIEnv;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static LAST_TICK_NS: AtomicU64 = AtomicU64::new(0);
static SMOOTH_FPS_X10: AtomicU64 = AtomicU64::new(600);

#[no_mangle]
pub extern "system" fn Java_com_movtery_zalithlauncher_VespeRustBridge_nativeGetOptimizedJvmFlags<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    ram_mb: jint,
) -> jstring {
    let min_ram = (ram_mb / 2).max(512);
    let flags = format!(
        "-Xms{}M -Xmx{}M -XX:+UseG1GC -XX:+UnlockExperimentalVMOptions -XX:G1NewSizePercent=20 -XX:G1ReservePercent=20 -XX:MaxGCPauseMillis=12 -XX:G1HeapRegionSize=32M -Dfml.ignoreInvalidMinecraftCertificates=true -Dfml.ignorePatchDiscrepancies=true",
        min_ram, ram_mb
    );
    env.new_string(flags)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_movtery_zalithlauncher_VespeRustBridge_nativeTickFrame(
    _env: JNIEnv,
    _class: JClass,
) -> jfloat {
    let now_ns = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);

    let prev_ns = LAST_TICK_NS.swap(now_ns, Ordering::Relaxed);
    if prev_ns > 0 && now_ns > prev_ns {
        let dt_ns = now_ns - prev_ns;
        let inst_fps_x10 = (10_000_000_000u64 / dt_ns).min(9990);
        let old_x10 = SMOOTH_FPS_X10.load(Ordering::Relaxed);
        let blended = (old_x10 * 9 + inst_fps_x10) / 10;
        SMOOTH_FPS_X10.store(blended, Ordering::Relaxed);
        return blended as f32 / 10.0;
    }
    60.0
}
