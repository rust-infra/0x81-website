package uk.x81.inkspeak

import android.speech.tts.TextToSpeech
import android.speech.tts.UtteranceProgressListener
import io.flutter.embedding.android.FlutterActivity
import io.flutter.embedding.engine.FlutterEngine
import io.flutter.plugin.common.MethodChannel
import java.util.Locale

class MainActivity : FlutterActivity() {
    private var tts: TextToSpeech? = null
    private var ttsReady = false
    private var pendingSpeak: (() -> Unit)? = null
    private var speakResult: MethodChannel.Result? = null

    override fun configureFlutterEngine(flutterEngine: FlutterEngine) {
        super.configureFlutterEngine(flutterEngine)
        tts = TextToSpeech(this) { status ->
            if (status == TextToSpeech.SUCCESS) {
                ttsReady = true
                tts?.setOnUtteranceProgressListener(object : UtteranceProgressListener() {
                    override fun onStart(utteranceId: String?) {}

                    override fun onDone(utteranceId: String?) {
                        runOnUiThread {
                            speakResult?.success(null)
                            speakResult = null
                        }
                    }

                    override fun onError(utteranceId: String?) {
                        runOnUiThread {
                            speakResult?.success(null)
                            speakResult = null
                        }
                    }
                })
                pendingSpeak?.invoke()
                pendingSpeak = null
            } else {
                pendingSpeak = null
            }
        }
        MethodChannel(flutterEngine.dartExecutor.binaryMessenger, "inkspeak/tts")
            .setMethodCallHandler { call, result ->
                when (call.method) {
                    "speak" -> {
                        val text = call.argument<String>("text")
                        if (text == null) {
                            result.success(null)
                            return@setMethodCallHandler
                        }
                        val language = call.argument<String>("language") ?: "en-US"
                        val rate = call.argument<Double>("rate") ?: 0.9
                        val voiceId = call.argument<String>("voiceId")
                        val action = {
                            val engine = tts
                            if (engine == null) {
                                result.success(null)
                            } else {
                                try {
                                    engine.language = Locale.forLanguageTag(language)
                                } catch (_: Exception) {
                                }
                                engine.setSpeechRate(rate.toFloat().coerceIn(0.5f, 1.5f))
                                if (!voiceId.isNullOrEmpty()) {
                                    val voice = engine.voices?.firstOrNull { it.name == voiceId }
                                    if (voice != null) engine.voice = voice
                                }
                                speakResult?.success(null)
                                speakResult = result
                                engine.speak(
                                    text,
                                    TextToSpeech.QUEUE_FLUSH,
                                    null,
                                    "inkspeak-${System.currentTimeMillis()}"
                                )
                            }
                        }
                        if (ttsReady) action() else pendingSpeak = action
                    }
                    "stop" -> {
                        speakResult?.success(null)
                        speakResult = null
                        tts?.stop()
                        result.success(null)
                    }
                    "getVoices" -> {
                        val voices = tts?.voices?.map {
                            mapOf(
                                "id" to it.name,
                                "name" to it.name,
                                "language" to it.locale.toLanguageTag()
                            )
                        } ?: emptyList()
                        result.success(voices)
                    }
                    else -> result.notImplemented()
                }
            }
    }

    override fun onDestroy() {
        tts?.stop()
        tts?.shutdown()
        tts = null
        super.onDestroy()
    }
}
