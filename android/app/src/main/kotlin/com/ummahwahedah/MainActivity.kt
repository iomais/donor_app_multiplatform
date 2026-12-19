package com.ummahwahedah

import android.content.Context
import android.os.Build
import android.os.VibrationEffect
import android.os.Vibrator
import android.os.VibratorManager
import io.flutter.embedding.android.FlutterActivity
import io.flutter.embedding.engine.FlutterEngine
import io.flutter.plugin.common.MethodChannel

class MainActivity : FlutterActivity() {
    private fun vibrator(): Vibrator = if (Build.VERSION.SDK_INT >= 31) {
        (getSystemService(Context.VIBRATOR_MANAGER_SERVICE) as VibratorManager).defaultVibrator
    } else {
        @Suppress("DEPRECATION")
        getSystemService(Context.VIBRATOR_SERVICE) as Vibrator
    }

    // amplitude <= 0 يعني الشدة الافتراضية للجهاز
    private fun buzz(ms: Long, amplitude: Int) {
        val v = vibrator()
        if (Build.VERSION.SDK_INT >= 26) {
            val amp = if (amplitude > 0 && v.hasAmplitudeControl()) {
                amplitude
            } else {
                VibrationEffect.DEFAULT_AMPLITUDE
            }
            v.vibrate(VibrationEffect.createOneShot(ms, amp))
        } else {
            @Suppress("DEPRECATION")
            v.vibrate(ms)
        }
    }

    override fun configureFlutterEngine(flutterEngine: FlutterEngine) {
        super.configureFlutterEngine(flutterEngine)
        MethodChannel(flutterEngine.dartExecutor.binaryMessenger, "donor_app/haptic")
            .setMethodCallHandler { call, result ->
                try {
                    when (call.method) {
                        // اهتزاز طويل — التحديد بالضغط المطول
                        "vibrate" -> buzz((call.argument<Int>("ms") ?: 60).toLong(), -1)
                        // نقرة قصيرة للتحديد — ٢٠ مللي بشدة منخفضة
                        "tick" -> buzz(
                            (call.argument<Int>("ms") ?: 20).toLong(),
                            call.argument<Int>("amplitude") ?: 60
                        )
                        else -> {
                            result.notImplemented()
                            return@setMethodCallHandler
                        }
                    }
                    result.success(true)
                } catch (e: Exception) {
                    result.error("vib", e.message, null)
                }
            }
    }
}
