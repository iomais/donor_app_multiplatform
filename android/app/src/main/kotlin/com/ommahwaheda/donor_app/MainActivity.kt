package com.ommahwaheda.donor_app

<<<<<<< HEAD
import android.content.Context
import android.os.Build
import android.os.VibrationEffect
import android.os.Vibrator
import android.os.VibratorManager
import io.flutter.embedding.android.FlutterActivity
import io.flutter.embedding.engine.FlutterEngine
import io.flutter.plugin.common.MethodChannel

class MainActivity : FlutterActivity() {
    override fun configureFlutterEngine(flutterEngine: FlutterEngine) {
        super.configureFlutterEngine(flutterEngine)
        MethodChannel(flutterEngine.dartExecutor.binaryMessenger, "donor_app/haptic")
            .setMethodCallHandler { call, result ->
                if (call.method == "vibrate") {
                    val ms = (call.argument<Int>("ms") ?: 60).toLong()
                    try {
                        val v: Vibrator = if (Build.VERSION.SDK_INT >= 31) {
                            (getSystemService(Context.VIBRATOR_MANAGER_SERVICE) as VibratorManager).defaultVibrator
                        } else {
                            @Suppress("DEPRECATION")
                            getSystemService(Context.VIBRATOR_SERVICE) as Vibrator
                        }
                        if (Build.VERSION.SDK_INT >= 26) {
                            v.vibrate(VibrationEffect.createOneShot(ms, VibrationEffect.DEFAULT_AMPLITUDE))
                        } else {
                            @Suppress("DEPRECATION")
                            v.vibrate(ms)
                        }
                        result.success(true)
                    } catch (e: Exception) {
                        result.error("vib", e.message, null)
                    }
                } else {
                    result.notImplemented()
                }
            }
    }
}
=======
import io.flutter.embedding.android.FlutterActivity

class MainActivity : FlutterActivity()
>>>>>>> 294b6650fd988347f7e6ac6edb22b830ca331a6f
