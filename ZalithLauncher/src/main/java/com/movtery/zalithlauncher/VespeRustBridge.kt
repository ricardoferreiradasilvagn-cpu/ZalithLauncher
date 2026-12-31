package com.movtery.zalithlauncher

object VespeRustBridge {
    private var loaded = false

    init {
        try {
            System.loadLibrary("vespe_189")
            loaded = true
        } catch (_: Throwable) {
            loaded = false
        }
    }

    fun isRustEngineActive(): Boolean = loaded

    fun getOptimizedJvmFlags(ramMb: Int): String {
        return if (loaded) {
            nativeGetOptimizedJvmFlags(ramMb)
        } else {
            "-Xms${(ramMb / 2).coerceAtLeast(512)}M -Xmx${ramMb}M -XX:+UseG1GC -XX:MaxGCPauseMillis=12"
        }
    }

    fun tickFrame(): Float {
        return if (loaded) nativeTickFrame() else 60.0f
    }

    private external fun nativeGetOptimizedJvmFlags(ramMb: Int): String
    private external fun nativeTickFrame(): Float
}
