import 'package:flutter/services.dart';

class NativeVoice {
  const NativeVoice({
    required this.id,
    required this.name,
    required this.language,
  });

  final String id;
  final String name;
  final String language;

  factory NativeVoice.fromMap(Map<dynamic, dynamic> map) => NativeVoice(
        id: '${map['id'] ?? ''}',
        name: '${map['name'] ?? ''}',
        language: '${map['language'] ?? ''}',
      );
}

class NativeTts {
  static const MethodChannel _channel = MethodChannel('inkspeak/tts');
  static const MethodChannel _events = MethodChannel('inkspeak/tts_events');

  Future<List<NativeVoice>> getVoices() async {
    final raw = await _channel.invokeMethod<List<dynamic>>('getVoices');
    if (raw == null) return const [];
    return raw
        .whereType<Map>()
        .map(NativeVoice.fromMap)
        .where((voice) => voice.id.isNotEmpty || voice.name.isNotEmpty)
        .toList();
  }

  Future<void> speak({
    required String text,
    required String language,
    required double rate,
    String? voiceId,
    Map<String, dynamic>? nowPlaying,
  }) async {
    await _channel.invokeMethod<void>('speak', {
      'text': text,
      'language': language,
      'rate': rate,
      'voiceId': voiceId,
      if (nowPlaying != null) 'nowPlaying': nowPlaying,
    });
  }

  Future<void> stop() async {
    await _channel.invokeMethod<void>('stop');
  }

  /// Clears lockscreen / notification Now Playing metadata when playback
  /// stops or the player screen is left.
  Future<void> clearNowPlaying() async {
    await _channel.invokeMethod<void>('clearNowPlaying');
  }

  /// Registers a callback fired when the user pauses/resumes from the lock
  /// screen or headset controls.
  void setControlCallback(void Function(bool paused)? onControl) {
    _events.setMethodCallHandler((call) async {
      if (call.method == 'control' && onControl != null) {
        onControl(call.arguments == true);
      }
      return null;
    });
  }
}
