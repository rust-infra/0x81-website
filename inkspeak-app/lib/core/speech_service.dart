import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'dart:typed_data';

import 'package:crypto/crypto.dart';
import 'package:http/http.dart' as http;
import 'package:just_audio/just_audio.dart';
import 'package:path_provider/path_provider.dart';

import 'api.dart';
import 'api_client.dart';
import 'config.dart';
import 'native_tts.dart';
import 'speech_settings.dart';
import 'storage.dart';
import 'voices.dart';

class SpeechService {
  SpeechService._();

  static final SpeechService instance = SpeechService._();

  final NativeTts _tts = NativeTts();
  final AudioPlayer _player = AudioPlayer();
  int _speakToken = 0;
  String? _podcastVoiceCacheKey;
  String? _podcastCoachVoiceId;
  String? _podcastLearnerVoiceId;
  String? _coachVoiceCacheKey;
  String? _coachVoiceCacheId;
  InkApi? _serverApiInstance;
  final Map<String, Uint8List> _prefetchCache = {};
  final Map<String, Future<Uint8List?>> _prefetchInFlight = {};
  static const int _prefetchCacheLimit = 64;
  static const int _prefetchConcurrency = 2;
  final List<_PrefetchTask> _prefetchQueue = [];
  int _prefetchActive = 0;

  InkApi _serverApi() {
    final base = AppConfig.apiBase;
    final authBase = AppConfig.authBase;
    final httpBase = AppConfig.httpApiBase;
    final existing = _serverApiInstance;
    if (existing != null &&
        existing.client.baseUrl == base &&
        existing.client.authBase == authBase &&
        existing.client.httpBase == httpBase) {
      return existing;
    }
    final api = InkApi(
      InkApiClient(
        baseUrl: base,
        authBase: authBase,
        httpBase: httpBase,
        getToken: () async => AppStorage.getString('inkspeak_token'),
      ),
    );
    _serverApiInstance = api;
    _podcastVoiceCacheKey = null;
    _coachVoiceCacheKey = null;
    return api;
  }

  String _aliyunKey(String voice, String text) => 'aliyun-$voice-$text';
  String _edgeKey(String voice, String text) => 'edge-$voice-$text';

  Future<File> _ttsCacheFile(String cacheKey, String extension) async {
    final dir = await getTemporaryDirectory();
    final digest = sha1.convert(utf8.encode(cacheKey)).toString();
    return File('${dir.path}/tts-$digest.$extension');
  }

  void _rememberPrefetch(String key, Uint8List bytes) {
    if (_prefetchCache.containsKey(key)) return;
    if (_prefetchCache.length >= _prefetchCacheLimit) {
      _prefetchCache.remove(_prefetchCache.keys.first);
    }
    _prefetchCache[key] = bytes;
  }

  /// 预热一句话的语音（Aliyun / Edge），等价于只含一句的批量预取。
  Future<void> prefetchSpeech(
    String text, {
    String? language,
    String? voice,
  }) =>
      prefetchSpeechBatch(
        [text],
        language: language,
        voice: voice,
      );

  /// 预热一组语音（Aliyun / Edge）。播客打开时/播放当前句时一次把后续若干句
  /// （以及下一集首句）排进预取队列，播放时命中内存/磁盘缓存，避免句间等待。
  /// [replace] 为 true 时先丢弃尚未开始的旧预取任务（例如跳转/切换集数后）。
  Future<void> prefetchSpeechBatch(
    Iterable<String> texts, {
    String? language,
    String? voice,
    bool replace = false,
  }) async {
    if (replace) _clearPendingPrefetch();
    final settings = await SpeechSettingsStore.load();
    if (!VoiceCatalog.supportsPrefetch(settings.provider)) return;
    final lang = language ?? 'en-US';
    final isEdge = settings.provider == 'edge';
    for (final text in texts) {
      final trimmed = text.trim();
      if (trimmed.isEmpty) continue;
      for (final segment in _splitByLanguage(trimmed)) {
        final languageCode = segment.lang == 'zh' ? 'zh-CN' : lang;
        final voiceName = VoiceCatalog.synthVoice(
          settings,
          segment.lang == 'zh',
          override: voice,
        );
        final key = isEdge
            ? _edgeKey(voiceName, segment.text)
            : _aliyunKey(voiceName, segment.text);
        if (_prefetchCache.containsKey(key) ||
            _prefetchInFlight.containsKey(key) ||
            _prefetchQueue.any((task) => task.key == key)) {
          continue;
        }
        _prefetchQueue.add(
          _PrefetchTask(
            key: key,
            text: segment.text,
            languageCode: languageCode,
            voice: voiceName,
            settings: settings,
            isEdge: isEdge,
          ),
        );
      }
    }
    _pumpPrefetchQueue();
  }

  void _clearPendingPrefetch() {
    _prefetchQueue.clear();
  }

  void _pumpPrefetchQueue() {
    while (
        _prefetchActive < _prefetchConcurrency && _prefetchQueue.isNotEmpty) {
      final task = _prefetchQueue.removeAt(0);
      if (_prefetchCache.containsKey(task.key) ||
          _prefetchInFlight.containsKey(task.key)) {
        continue;
      }
      _prefetchActive += 1;
      final future = task.isEdge
          ? _fetchEdgeAudio(
              task.text,
              task.languageCode,
              task.voice,
              task.settings,
            )
          : _fetchAliyunAudio(
              task.text,
              task.languageCode,
              task.voice,
              task.settings,
            );
      _prefetchInFlight[task.key] = future;
      unawaited(() async {
        try {
          final bytes = await future;
          if (bytes != null && bytes.isNotEmpty) {
            _rememberPrefetch(task.key, bytes);
            await _persistPrefetch(
              task.key,
              bytes,
              task.isEdge ? 'mp3' : 'wav',
              task.settings.cacheEnabled,
            );
          }
        } catch (_) {
          // 预取失败不影响正常播放路径。
        } finally {
          _prefetchInFlight.remove(task.key);
          _prefetchActive -= 1;
          _pumpPrefetchQueue();
        }
      }());
    }
  }

  Future<void> _persistPrefetch(
    String cacheKey,
    Uint8List bytes,
    String extension,
    bool cacheEnabled,
  ) async {
    if (!cacheEnabled) return;
    try {
      final file = await _ttsCacheFile(cacheKey, extension);
      if (await file.exists()) return;
      await file.writeAsBytes(bytes, flush: true);
    } catch (_) {
      // 磁盘缓存失败不影响内存预取。
    }
  }

  /// 取出预取结果：优先内存缓存，其次进行中的请求，最后把还在队列里的同一句
  /// 提升为立即执行，避免重复合成。
  Future<Uint8List?> _takePrefetch(String cacheKey) async {
    final cached = _prefetchCache.remove(cacheKey);
    if (cached != null) return cached;
    var inFlight = _prefetchInFlight[cacheKey];
    inFlight ??= _promoteQueuedPrefetch(cacheKey);
    if (inFlight != null) {
      Uint8List? bytes;
      try {
        bytes = await inFlight;
      } catch (_) {}
      _prefetchCache.remove(cacheKey);
      return bytes;
    }
    return null;
  }

  /// 如果 [cacheKey] 还在预取队列中，立即提升为进行中并返回它的 future，
  /// 这样用户点播到尚未预取到的句子时可以直接等待同一个请求。
  Future<Uint8List?>? _promoteQueuedPrefetch(String cacheKey) {
    final index = _prefetchQueue.indexWhere((task) => task.key == cacheKey);
    if (index < 0) return null;
    final task = _prefetchQueue.removeAt(index);
    if (_prefetchInFlight.containsKey(cacheKey)) {
      return _prefetchInFlight[cacheKey];
    }
    _prefetchActive += 1;
    final future = task.isEdge
        ? _fetchEdgeAudio(
            task.text,
            task.languageCode,
            task.voice,
            task.settings,
          )
        : _fetchAliyunAudio(
            task.text,
            task.languageCode,
            task.voice,
            task.settings,
          );
    _prefetchInFlight[cacheKey] = future;
    unawaited(() async {
      try {
        final bytes = await future;
        if (bytes != null && bytes.isNotEmpty) {
          _rememberPrefetch(cacheKey, bytes);
          await _persistPrefetch(
            cacheKey,
            bytes,
            task.isEdge ? 'mp3' : 'wav',
            task.settings.cacheEnabled,
          );
        }
      } catch (_) {
        // 预取失败不影响正常播放路径。
      } finally {
        _prefetchInFlight.remove(cacheKey);
        _prefetchActive -= 1;
        _pumpPrefetchQueue();
      }
    }());
    return future;
  }

  Future<Uint8List?> _fetchAliyunAudio(
    String text,
    String languageCode,
    String voice,
    SpeechSettings settings,
  ) async {
    final cacheKey = _aliyunKey(voice, text);
    if (settings.cacheEnabled) {
      try {
        final file = await _ttsCacheFile(cacheKey, 'wav');
        if (await file.exists()) {
          final bytes = await file.readAsBytes();
          if (bytes.isNotEmpty) return bytes;
        }
      } catch (_) {}
    }
    // 1) 优先走服务端：管理端统一配置 DashScope Key，App 不持有密钥。
    try {
      final bytes = await _serverApi().synthesizeSpeech(
        text,
        language: languageCode,
        voice: voice,
      );
      if (bytes.isNotEmpty) return bytes;
    } catch (_) {
      // 服务端未配置 / 未登录 / 网络失败时回退到客户端 Key。
    }
    // 2) 兼容客户端自带 DashScope Key（旧设置项）。
    final key = settings.aliyunKey.trim();
    if (key.isEmpty) return null;
    final model =
        settings.aliyunModel.isEmpty || settings.aliyunModel == 'qwen-tts'
            ? 'qwen3-tts-flash'
            : settings.aliyunModel;
    final response = await http
        .post(
          Uri.parse(
            'https://dashscope.aliyuncs.com/api/v1/services/aigc/multimodal-generation/generation',
          ),
          headers: {
            'Content-Type': 'application/json',
            'Authorization': 'Bearer $key',
          },
          body: jsonEncode({
            'model': model,
            'input': {
              'text': text,
              'voice': voice,
              'language_type': languageCode == 'zh-CN' ? 'Chinese' : 'English',
            },
          }),
        )
        .timeout(const Duration(seconds: 45));
    if (response.statusCode < 200 || response.statusCode >= 300) {
      return null;
    }
    final decoded = jsonDecode(response.body);
    final audioUrl = decoded is Map
        ? (decoded['output']?['audio']?['url'] as String?)
        : null;
    if (audioUrl == null || audioUrl.isEmpty) return null;
    final audioResponse = await http
        .get(Uri.parse(audioUrl))
        .timeout(const Duration(seconds: 60));
    if (audioResponse.statusCode < 200 || audioResponse.statusCode >= 300) {
      return null;
    }
    return audioResponse.bodyBytes;
  }

  Future<Uint8List?> _fetchEdgeAudio(
    String text,
    String languageCode,
    String voice,
    SpeechSettings settings,
  ) async {
    final cacheKey = _edgeKey(voice, text);
    if (settings.cacheEnabled) {
      try {
        final file = await _ttsCacheFile(cacheKey, 'mp3');
        if (await file.exists()) {
          final bytes = await file.readAsBytes();
          if (bytes.isNotEmpty) return bytes;
        }
      } catch (_) {}
    }
    try {
      final bytes = await _serverApi().synthesizeSpeech(
        text,
        language: languageCode,
        voice: voice,
        provider: 'edge',
      );
      if (bytes.isNotEmpty) return bytes;
    } catch (_) {
      // 服务端不可达 / 未登录 / Edge 失败时交给调用方回退系统 TTS。
    }
    return null;
  }

  Future<List<VoiceOption>> getSystemVoices() async {
    try {
      final raw = await _tts.getVoices();
      return raw
          .map(
            (voice) => VoiceOption(
              id: voice.id,
              name: '${voice.name} (${voice.language})',
              language: voice.language,
            ),
          )
          .toList();
    } catch (_) {
      return [];
    }
  }

  Future<String?> pickPodcastVoice(String role) async {
    final settings = await SpeechSettingsStore.load();
    if (!VoiceCatalog.isSystem(settings.provider)) return null;
    final voices = (await getSystemVoices())
        .where((voice) => voice.language.toLowerCase().startsWith('en'))
        .toList();
    if (voices.isEmpty) return null;
    final key =
        '${voices.map((voice) => voice.id).join('|')}|${settings.speechVoice}';
    if (_podcastVoiceCacheKey != key) {
      final coach = _choosePodcastVoice(
        voices,
        settings.speechVoice,
        kPodcastCoachVoiceHints,
        null,
      );
      final learner = _choosePodcastVoice(
        voices,
        null,
        kPodcastLearnerVoiceHints,
        coach?.id,
      );
      _podcastCoachVoiceId = coach?.id;
      _podcastLearnerVoiceId = learner?.id;
      _podcastVoiceCacheKey = key;
    }
    return role == 'user' ? _podcastLearnerVoiceId : _podcastCoachVoiceId;
  }

  /// Picks a native system voice for the coach by gender when the app uses
  /// the system TTS provider. Returns null for server/cloud providers.
  Future<String?> pickCoachVoice(String gender, {bool zh = false}) async {
    final settings = await SpeechSettingsStore.load();
    if (!VoiceCatalog.isSystem(settings.provider)) return null;
    final voices = (await getSystemVoices()).where((voice) {
      final lang = voice.language.toLowerCase();
      if (lang.startsWith(zh ? 'zh' : 'en')) return true;
      return zh && RegExp(r'cmn|yue').hasMatch(lang);
    }).toList();
    if (voices.isEmpty) return null;
    final current = zh ? settings.speechZhVoice : settings.speechVoice;
    final key =
        '${voices.map((voice) => voice.id).join('|')}|$current|$gender|$zh';
    if (_coachVoiceCacheKey != key) {
      final picked = _choosePodcastVoice(
        voices,
        current,
        gender == 'male' ? kMaleVoiceHints : kFemaleVoiceHints,
        null,
      );
      _coachVoiceCacheId = picked?.id;
      _coachVoiceCacheKey = key;
    }
    return _coachVoiceCacheId;
  }

  String? _genderVoiceOverride(
    SpeechSettings settings,
    String lang,
    String? gender,
  ) =>
      VoiceCatalog.genderVoice(settings, zh: lang == 'zh', gender: gender);

  VoiceOption? _choosePodcastVoice(
    List<VoiceOption> voices,
    String? preferredId,
    List<String> hints,
    String? avoidId,
  ) =>
      VoiceCatalog.chooseByHints(
        voices,
        preferredId: preferredId,
        hints: hints,
        avoidId: avoidId,
      );

  void Function(bool paused)? onNativeControl;

  Future<void> speak(
    String text, {
    String? language,
    double? rate,
    String? voiceId,
    Map<String, dynamic>? nowPlaying,
    String? scenarioGender,
    void Function()? onStart,
    void Function()? onFallback,
  }) async {
    final trimmed = text.trim();
    if (trimmed.isEmpty) return;
    final token = ++_speakToken;
    await stopSpeakingInternal(incrementToken: false);
    if (token != _speakToken) return;

    final settings = await SpeechSettingsStore.load();
    if (token != _speakToken) return;
    final speed = (rate ?? settings.speechSpeed).clamp(0.5, 1.5).toDouble();
    final segments = _splitByLanguage(trimmed);
    final gender = scenarioGender == 'male' || scenarioGender == 'female'
        ? scenarioGender
        : null;
    final nativeGenderEn = gender == null ? null : await pickCoachVoice(gender);
    final nativeGenderZh =
        gender == null ? null : await pickCoachVoice(gender, zh: true);
    if (token != _speakToken) return;
    var started = false;
    var fallbackNotified = false;
    void handleStart() {
      if (started) return;
      started = true;
      onStart?.call();
    }

    for (final segment in segments) {
      if (token != _speakToken) return;
      final voiceOverride =
          _genderVoiceOverride(settings, segment.lang, gender);
      var played = false;
      try {
        played = await _speakWithProvider(
          segment.text,
          settings,
          segment.lang,
          speed,
          token,
          voiceOverride: voiceOverride,
          onStart: handleStart,
        );
      } catch (_) {
        played = false;
      }
      if (token != _speakToken) return;
      if (!played) {
        if (!fallbackNotified && !VoiceCatalog.isSystem(settings.provider)) {
          fallbackNotified = true;
          onFallback?.call();
        }
        final segmentLanguage =
            segment.lang == 'zh' ? 'zh-CN' : (language ?? 'en-US');
        final segmentVoiceId = segment.lang == 'zh'
            ? (nativeGenderZh ?? settings.speechZhVoice)
            : (nativeGenderEn ??
                voiceId ??
                (VoiceCatalog.isSystem(settings.provider)
                    ? settings.speechVoice
                    : null));
        try {
          await _speakNative(
            segment.text,
            speed,
            segmentLanguage,
            segmentVoiceId,
            token,
            nowPlaying: nowPlaying,
            onStart: handleStart,
          );
        } catch (_) {
          // Skip failed native segment without blocking the rest.
        }
      }
      if (token != _speakToken) return;
      await Future<void>.delayed(const Duration(milliseconds: 120));
    }
  }

  Future<void> stopSpeaking() => stopSpeakingInternal(incrementToken: true);

  /// Wires lock-screen pause/resume callbacks reported by the native TTS
  /// bridge (iOS MPRemoteCommandCenter / Android MediaSession).
  void setNativeControlCallback(void Function(bool paused)? callback) {
    onNativeControl = callback;
    _tts.setControlCallback((paused) => onNativeControl?.call(paused));
  }

  Future<void> stopSpeakingInternal({required bool incrementToken}) async {
    if (incrementToken) _speakToken += 1;
    try {
      await _tts.stop();
    } catch (_) {}
    try {
      await _player.pause();
      await _player.stop();
    } catch (_) {}
  }

  Future<void> _speakNative(
    String text,
    double speed,
    String language,
    String? voiceId,
    int token, {
    Map<String, dynamic>? nowPlaying,
    void Function()? onStart,
  }) async {
    if (token != _speakToken) return;
    try {
      await _tts.stop();
    } catch (_) {}
    await Future<void>.delayed(const Duration(milliseconds: 100));
    if (token != _speakToken) return;
    try {
      onStart?.call();
      await _tts.speak(
        text: text,
        language: language,
        rate: speed,
        voiceId: voiceId,
        nowPlaying: nowPlaying,
      );
    } catch (_) {}
  }

  Future<bool> _speakWithProvider(
    String text,
    SpeechSettings settings,
    String lang,
    double speed,
    int token, {
    String? voiceOverride,
    void Function()? onStart,
  }) async {
    switch (settings.provider) {
      case 'google':
        if (settings.googleKey.trim().isEmpty) return false;
        final voice = VoiceCatalog.synthVoice(
          settings,
          lang == 'zh',
          override: voiceOverride,
        );
        final languageCode = lang == 'zh'
            ? 'cmn-CN'
            : (settings.googleLanguage.isEmpty
                ? 'en-US'
                : settings.googleLanguage);
        final response = await http
            .post(
              Uri.parse(
                'https://texttospeech.googleapis.com/v1/text:synthesize?key=${Uri.encodeQueryComponent(settings.googleKey)}',
              ),
              headers: {'Content-Type': 'application/json'},
              body: jsonEncode({
                'input': {'text': text},
                'voice': {'languageCode': languageCode, 'name': voice},
                'audioConfig': {
                  'audioEncoding': 'MP3',
                  'speakingRate': speed,
                },
              }),
            )
            .timeout(const Duration(seconds: 25));
        if (response.statusCode < 200 || response.statusCode >= 300) {
          return false;
        }
        final data = jsonDecode(response.body) as Map<String, dynamic>;
        final audio = data['audioContent'] as String?;
        if (audio == null || audio.isEmpty) return false;
        return _playBytes(
          base64Decode(audio),
          'google-$voice-$text',
          settings.cacheEnabled,
          token,
          speed: speed,
          onStart: onStart,
        );
      case 'elevenlabs':
        if (settings.elevenLabsKey.trim().isEmpty) return false;
        final voiceId = VoiceCatalog.synthVoice(
          settings,
          lang == 'zh',
          override: voiceOverride,
        );
        final response = await http
            .post(
              Uri.parse('https://api.elevenlabs.io/v1/text-to-speech/$voiceId'),
              headers: {
                'Content-Type': 'application/json',
                'xi-api-key': settings.elevenLabsKey,
              },
              body: jsonEncode({
                'text': text,
                'model_id': settings.elevenLabsModel.isEmpty
                    ? 'eleven_turbo_v2_5'
                    : settings.elevenLabsModel,
                'voice_settings': {
                  'stability': 0.5,
                  'similarity_boost': 0.75,
                  'style': 0.3,
                },
              }),
            )
            .timeout(const Duration(seconds: 25));
        if (response.statusCode < 200 || response.statusCode >= 300) {
          return false;
        }
        return _playBytes(
          response.bodyBytes,
          'eleven-$voiceId-$text',
          settings.cacheEnabled,
          token,
          speed: speed,
          onStart: onStart,
        );
      case 'aliyun':
        final voice = VoiceCatalog.synthVoice(
          settings,
          lang == 'zh',
          override: voiceOverride,
        );
        final languageCode = lang == 'zh' ? 'zh-CN' : 'en-US';
        final cacheKey = _aliyunKey(voice, text);
        Uint8List? bytes = await _takePrefetch(cacheKey);
        bytes ??= await _fetchAliyunAudio(text, languageCode, voice, settings);
        if (bytes == null || bytes.isEmpty) return false;
        return _playBytes(
          bytes,
          cacheKey,
          settings.cacheEnabled,
          token,
          speed: speed,
          extension: 'wav',
          onStart: onStart,
        );
      case 'edge':
        final voice = VoiceCatalog.synthVoice(
          settings,
          lang == 'zh',
          override: voiceOverride,
        );
        final languageCode = lang == 'zh' ? 'zh-CN' : 'en-US';
        final cacheKey = _edgeKey(voice, text);
        Uint8List? bytes = await _takePrefetch(cacheKey);
        bytes ??= await _fetchEdgeAudio(text, languageCode, voice, settings);
        if (bytes == null || bytes.isEmpty) return false;
        return _playBytes(
          bytes,
          cacheKey,
          settings.cacheEnabled,
          token,
          speed: speed,
          extension: 'mp3',
          onStart: onStart,
        );
      default:
        return false;
    }
  }

  Future<bool> _playBytes(
    List<int> bytes,
    String cacheKey,
    bool cacheEnabled,
    int token, {
    double? speed,
    String extension = 'mp3',
    void Function()? onStart,
  }) async {
    if (token != _speakToken) return false;
    try {
      final dir = await getTemporaryDirectory();
      final digest = sha1.convert(utf8.encode(cacheKey)).toString();
      final name = cacheEnabled
          ? 'tts-$digest.$extension'
          : 'tts-${DateTime.now().millisecondsSinceEpoch}-$token.$extension';
      final file = File('${dir.path}/$name');
      if (!(cacheEnabled && await file.exists())) {
        await file.writeAsBytes(bytes, flush: true);
      }
      if (token != _speakToken) return false;
      await _player.stop();
      await _player.setFilePath(file.path);
      if (speed != null) {
        try {
          await _player.setSpeed(speed.clamp(0.5, 2.0).toDouble());
        } catch (_) {}
      }
      if (token != _speakToken) return false;
      onStart?.call();
      await _player.play();
      return token == _speakToken;
    } catch (_) {
      return false;
    }
  }

  Future<int> clearAudioCache() async {
    _prefetchCache.clear();
    _clearPendingPrefetch();
    try {
      final dir = await getTemporaryDirectory();
      var cleared = 0;
      await for (final entity in dir.list()) {
        if (entity is File) {
          final name = entity.uri.pathSegments.isNotEmpty
              ? entity.uri.pathSegments.last
              : '';
          if (name.startsWith('tts-')) {
            try {
              await entity.delete();
              cleared += 1;
            } catch (_) {}
          }
        }
      }
      return cleared;
    } catch (_) {
      return 0;
    }
  }
}

class _LangSegment {
  const _LangSegment(this.text, this.lang);
  final String text;
  final String lang;
}

class _PrefetchTask {
  const _PrefetchTask({
    required this.key,
    required this.text,
    required this.languageCode,
    required this.voice,
    required this.settings,
    required this.isEdge,
  });

  final String key;
  final String text;
  final String languageCode;
  final String voice;
  final SpeechSettings settings;
  final bool isEdge;
}

bool _isCjk(String char) {
  final code = char.runes.first;
  return (code >= 0x4e00 && code <= 0x9fff) ||
      (code >= 0x3000 && code <= 0x303f) ||
      (code >= 0xff00 && code <= 0xffef);
}

List<_LangSegment> _splitByLanguage(String text) {
  final segments = <_LangSegment>[];
  var current = StringBuffer();
  String? currentLang;
  for (final char in text.split('')) {
    final charLang = _isCjk(char) ? 'zh' : 'en';
    if (currentLang == null) {
      currentLang = charLang;
      current.write(char);
    } else if (currentLang == charLang) {
      current.write(char);
    } else {
      segments.add(_LangSegment(current.toString(), currentLang));
      current = StringBuffer(char);
      currentLang = charLang;
    }
  }
  if (current.isNotEmpty && currentLang != null) {
    segments.add(_LangSegment(current.toString(), currentLang));
  }
  return segments;
}
