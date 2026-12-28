import 'dart:convert';
import 'dart:typed_data';

import 'package:http/http.dart' as http;
import 'package:http_parser/http_parser.dart';

import 'models.dart';
import 'api_client.dart';
import 'config.dart';

class KimiDeviceInfo {
  const KimiDeviceInfo({
    required this.deviceCode,
    required this.userCode,
    required this.verificationUri,
    required this.verificationUriComplete,
    required this.expiresIn,
    required this.interval,
  });

  final String deviceCode;
  final String userCode;
  final String verificationUri;
  final String verificationUriComplete;
  final int expiresIn;
  final int interval;

  factory KimiDeviceInfo.fromJson(Map<String, dynamic> json) => KimiDeviceInfo(
        deviceCode: '${json['device_code'] ?? ''}',
        userCode: '${json['user_code'] ?? ''}',
        verificationUri: '${json['verification_uri'] ?? ''}',
        verificationUriComplete: '${json['verification_uri_complete'] ?? ''}',
        expiresIn: (json['expires_in'] as num?)?.toInt() ?? 600,
        interval: (json['interval'] as num?)?.toInt() ?? 5,
      );
}

class LoginResult {
  const LoginResult({required this.token, required this.user});

  final String token;
  final User user;
}

class KimiPollResult {
  const KimiPollResult.ok(this.login) : pending = false;
  const KimiPollResult.pending()
      : pending = true,
        login = null;

  final bool pending;
  final LoginResult? login;
}

Map<String, dynamic> _asMap(dynamic value) {
  if (value is Map<String, dynamic>) return value;
  if (value is Map) return value.map((k, v) => MapEntry(k.toString(), v));
  return <String, dynamic>{};
}

List<dynamic> _asList(dynamic value) => value is List ? value : const [];

class InkApi {
  InkApi(this.client);

  final InkApiClient client;

  // ==================== Vocabulary ====================

  Future<List<Deck>> listDecks() async {
    final data = await client.request('/api/decks');
    return _asList(data).map((e) => Deck.fromJson(_asMap(e))).toList();
  }

  Future<Deck> createDeck({
    required String name,
    String? description,
    String? color,
  }) async {
    final data = await client.request(
      '/api/decks',
      method: 'POST',
      body: {
        'name': name,
        if (description != null && description.isNotEmpty)
          'description': description,
        if (color != null) 'color': color,
      },
    );
    return Deck.fromJson(_asMap(data));
  }

  Future<Deck> updateDeck(
    String deckId, {
    String? name,
    String? description,
    String? color,
  }) async {
    final data = await client.request(
      '/api/decks/${Uri.encodeComponent(deckId)}',
      method: 'PUT',
      body: {
        if (name != null) 'name': name,
        if (description != null) 'description': description,
        if (color != null) 'color': color,
      },
    );
    return Deck.fromJson(_asMap(data));
  }

  Future<void> deleteDeck(String deckId) async {
    await client.request(
      '/api/decks/${Uri.encodeComponent(deckId)}',
      method: 'DELETE',
    );
  }

  Future<List<VocabCard>> listCards(String deckId) async {
    final data = await client.request(
      '/api/decks/${Uri.encodeComponent(deckId)}/cards',
    );
    return _asList(data).map((e) => VocabCard.fromJson(_asMap(e))).toList();
  }

  Future<VocabCard> createCard(
    String deckId, {
    required String front,
    required String back,
    String? pronunciation,
    List<String>? tags,
    List<CardExample>? examples,
  }) async {
    final data = await client.request(
      '/api/decks/${Uri.encodeComponent(deckId)}/cards',
      method: 'POST',
      body: {
        'front': front,
        'back': back,
        if (pronunciation != null && pronunciation.isNotEmpty)
          'pronunciation': pronunciation,
        if (tags != null && tags.isNotEmpty) 'tags': tags,
        if (examples != null && examples.isNotEmpty)
          'examples': examples.map((e) => e.toJson()).toList(),
      },
    );
    return VocabCard.fromJson(_asMap(data));
  }

  Future<VocabCard> updateCard(
    String cardId, {
    String? front,
    String? back,
    String? pronunciation,
    bool clearPronunciation = false,
    List<String>? tags,
    List<CardExample>? examples,
  }) async {
    final data = await client.request(
      '/api/cards/${Uri.encodeComponent(cardId)}',
      method: 'PUT',
      body: {
        if (front != null) 'front': front,
        if (back != null) 'back': back,
        if (clearPronunciation)
          'pronunciation': null
        else if (pronunciation != null)
          'pronunciation': pronunciation,
        if (tags != null) 'tags': tags,
        if (examples != null)
          'examples': examples.map((e) => e.toJson()).toList(),
      },
    );
    return VocabCard.fromJson(_asMap(data));
  }

  Future<void> deleteCard(String cardId) async {
    await client.request(
      '/api/cards/${Uri.encodeComponent(cardId)}',
      method: 'DELETE',
    );
  }

  Future<List<StudyCard>> listStudyCards(String deckId) async {
    final data = await client.request(
      '/api/decks/${Uri.encodeComponent(deckId)}/study-cards',
    );
    return _asList(data).map((e) => StudyCard.fromJson(_asMap(e))).toList();
  }

  Future<StudyQueue> getStudyQueue() async {
    final data = await client.request('/api/study/queue');
    return StudyQueue.fromJson(_asMap(data));
  }

  Future<CardProgress> upsertCardProgress(
    String cardId, {
    required String srsStatus,
    required int interval,
    required int repetitions,
    required double easeFactor,
    required String dueDate,
    String? lastReviewedAt,
  }) async {
    final data = await client.request(
      '/api/card-progress/${Uri.encodeComponent(cardId)}',
      method: 'PUT',
      body: {
        'srs_status': srsStatus,
        'interval': interval,
        'repetitions': repetitions,
        'ease_factor': easeFactor,
        'due_date': dueDate,
        if (lastReviewedAt != null) 'last_reviewed_at': lastReviewedAt,
      },
    );
    return CardProgress.fromJson(_asMap(data));
  }

  Future<void> createReviewLog({
    required String cardId,
    required String deckId,
    required String rating,
    int? timeMs,
  }) async {
    await client.request(
      '/api/review-logs',
      method: 'POST',
      body: {
        'card_id': cardId,
        'deck_id': deckId,
        'rating': rating,
        if (timeMs != null) 'time_ms': timeMs,
      },
    );
  }

  Future<UserSettings> fetchUserSettings() async {
    final data = await client.request('/api/settings');
    return UserSettings.fromJson(_asMap(data));
  }

  Future<UserSettings> saveUserSettings(UserSettings settings) async {
    final data = await client.request(
      '/api/settings',
      method: 'PUT',
      body: {'settings': settings.toJson()},
    );
    return UserSettings.fromJson(_asMap(data));
  }

  Future<List<DailyTrendPoint>> getDailyTrend({int days = 7}) async {
    final data = await client.request('/api/study/daily-trend?days=$days');
    return _asList(data)
        .map((e) => DailyTrendPoint.fromJson(_asMap(e)))
        .toList();
  }

  // ==================== Podcast ====================

  Future<AppRemoteConfig> getAppConfig() async {
    final data = await client.request('/api/config', auth: false);
    return AppRemoteConfig.fromJson(_asMap(data));
  }

  Future<PodcastResolved> resolvePodcast(String url) async {
    final data = await client.request(
      '/api/podcast/resolve',
      method: 'POST',
      body: {'url': url},
      auth: false,
    );
    return PodcastResolved.fromJson(_asMap(data));
  }

  Future<List<String>> translatePodcast(String videoId) async {
    final data = await client.request(
      '/api/podcast/translate/${Uri.encodeComponent(videoId)}',
      auth: false,
    );
    return _asList(_asMap(data)['translations']).map((e) => '$e').toList();
  }

  // ==================== Auth ====================

  Future<KimiDeviceInfo> kimiDevice(String deviceId) async {
    final data = await client.request(
      '/api/auth/kimi/device',
      method: 'POST',
      body: {'device_id': deviceId},
      auth: false,
      overrideBase: client.authBase,
    );
    return KimiDeviceInfo.fromJson(_asMap(data));
  }

  Future<KimiPollResult> kimiTokenPoll({
    required String deviceCode,
    required String deviceId,
  }) async {
    final client = http.Client();
    try {
      final response = await client
          .post(
            Uri.parse('${this.client.authBase}/api/auth/kimi/token'),
            headers: {'Content-Type': 'application/json'},
            body: jsonEncode({
              'device_code': deviceCode,
              'device_id': deviceId,
            }),
          )
          .timeout(const Duration(seconds: 20));
      dynamic body;
      try {
        body = jsonDecode(response.body);
      } catch (_) {
        body = null;
      }
      final map = _asMap(body);
      final data = _asMap(map['data']);
      if (response.statusCode >= 200 &&
          response.statusCode < 300 &&
          map['success'] == true &&
          data['token'] != null) {
        return KimiPollResult.ok(
          LoginResult(
            token: '${data['token']}',
            user: User.fromJson(_asMap(data['user'])),
          ),
        );
      }
      final message = '${_asMap(map['error'])['message'] ?? ''}';
      if (RegExp(r'authorization_pending|slow_down|pending',
              caseSensitive: false)
          .hasMatch(message)) {
        return const KimiPollResult.pending();
      }
      throw ApiException(
        response.statusCode,
        message.isNotEmpty
            ? message
            : 'Login polling failed (${response.statusCode})',
      );
    } finally {
      client.close();
    }
  }

  Future<LoginResult> googleMobileLogin(String code) async {
    final data = await client.request(
      '/api/auth/google/mobile',
      method: 'POST',
      body: {'code': code},
      auth: false,
      overrideBase: client.authBase,
    );
    final map = _asMap(data);
    return LoginResult(
      token: '${map['token'] ?? ''}',
      user: User.fromJson(_asMap(map['user'])),
    );
  }

  // ==================== Coach ====================

  Future<CoachQuotaStatus> getCoachQuota() async {
    final data = await client.request('/api/coach/quota');
    return CoachQuotaStatus.fromJson(_asMap(data));
  }

  /// 服务端语音识别：上传录音字节（如 m4a/wav），返回转写文本。
  ///
  /// 需要服务端已在管理端配置并启用 STT（`/api/coach/quota` 的 `stt_configured`）。
  /// 未配置时服务端返回 503；超出上限返回 429。`language` 传 BCP-47（如 `en-US`）。
  Future<String> transcribeAudio(
    Uint8List bytes, {
    required String filename,
    required String mimeType,
    String? language,
    Duration timeout = const Duration(seconds: 60),
  }) async {
    final request = http.MultipartRequest(
      'POST',
      Uri.parse('${client.baseUrl}/api/coach/transcribe'),
    );
    request.files.add(
      http.MultipartFile.fromBytes(
        'audio',
        bytes,
        filename: filename,
        contentType: MediaType.parse(mimeType),
      ),
    );
    if (language != null && language.trim().isNotEmpty) {
      request.fields['language'] = language.trim();
    }
    final data = await client.sendMultipart(request, timeout: timeout);
    return '${_asMap(data)['text'] ?? ''}';
  }

  /// 服务端语音合成：把文本交给服务端（阿里云百炼 / Edge TTS），返回音频字节
  /// （阿里云为 WAV，Edge 为 MP3）。`provider` 缺省时使用管理端默认配置。
  Future<Uint8List> synthesizeSpeech(
    String text, {
    String? language,
    String? voice,
    String? provider,
    int? rate,
    Duration timeout = const Duration(seconds: 90),
  }) async {
    return client.requestBytes(
      '/api/coach/tts',
      method: 'POST',
      body: {
        'text': text,
        if (language != null && language.trim().isNotEmpty)
          'language': language.trim(),
        if (voice != null && voice.trim().isNotEmpty) 'voice': voice.trim(),
        if (provider != null && provider.trim().isNotEmpty)
          'provider': provider.trim(),
        if (rate != null) 'rate': rate,
      },
      timeout: timeout,
    );
  }

  Future<List<CoachScenario>> listCoachScenarios(String locale) async {
    final data = await client.request(
      '/api/coach/scenarios?locale=${Uri.encodeComponent(locale)}',
    );
    return _asList(data).map((e) => CoachScenario.fromJson(_asMap(e))).toList();
  }

  Future<CoachScenario> draftCoachScenario({
    required String description,
    required String locale,
  }) async {
    final data = await client.request(
      '/api/coach/scenario/draft',
      method: 'POST',
      body: {'description': description, 'locale': locale},
    );
    return CoachScenario.fromJson(_asMap(data));
  }

  Future<CoachTurnResponse> postCoachTurn({
    required CoachScenario scenario,
    required List<CoachTurn> history,
    required String userText,
    required int completedTurns,
    required String coachMode,
    required String locale,
    InterviewContext? interview,
    Duration timeout = const Duration(seconds: 75),
  }) async {
    final data = await client.request(
      '/api/coach/turn',
      method: 'POST',
      timeout: timeout,
      body: {
        'scenario': scenario.toJson(),
        if (scenario.isPreset) 'scenario_id': scenario.id,
        'history': history.map((e) => e.toJson()).toList(),
        'user_text': userText,
        'completed_turns': completedTurns,
        'coach_mode': coachMode,
        'locale': locale,
        if (interview != null) 'interview': interview.toJson(),
      },
    );
    return CoachTurnResponse.fromJson(_asMap(data));
  }

  Future<CoachSummaryResponse> postCoachSummary({
    required CoachScenario scenario,
    required List<CoachTurn> history,
    required String locale,
    InterviewContext? interview,
  }) async {
    final data = await client.request(
      '/api/coach/summary',
      method: 'POST',
      timeout: const Duration(seconds: 90),
      body: {
        'scenario': scenario.toJson(),
        if (scenario.isPreset) 'scenario_id': scenario.id,
        'history': history.map((e) => e.toJson()).toList(),
        'locale': locale,
        if (interview != null) 'interview': interview.toJson(),
      },
    );
    return CoachSummaryResponse.fromJson(_asMap(data));
  }

  Future<String> postInterviewProfile({
    required String kind,
    required String text,
  }) async {
    final data = await client.request(
      '/api/coach/interview/profile',
      method: 'POST',
      timeout: const Duration(seconds: 90),
      body: {'kind': kind, 'text': text},
    );
    return '${_asMap(data)['profile'] ?? ''}';
  }

  // ==================== Rehearse course podcast ====================

  Map<String, dynamic> _podcastTranslationsBody({
    required String episodeId,
    required String sourceHash,
    required String? title,
    required List<({String speaker, String text})> turns,
  }) =>
      {
        'episode_id': episodeId,
        'source_hash': sourceHash,
        if (title != null) 'title': title,
        'turns': turns
            .map((turn) => {'speaker': turn.speaker, 'text': turn.text})
            .toList(),
      };

  Future<PodcastTranslationsResponse> getPodcastTranslations({
    required String episodeId,
    required String sourceHash,
    String? title,
    required List<({String speaker, String text})> turns,
  }) async {
    final data = await client.request(
      '/api/rehearse/podcast/translations',
      method: 'POST',
      body: _podcastTranslationsBody(
        episodeId: episodeId,
        sourceHash: sourceHash,
        title: title,
        turns: turns,
      ),
      overrideBase: AppConfig.rehearseApiBase,
    );
    return PodcastTranslationsResponse.fromJson(_asMap(data));
  }

  Future<PodcastTranslationsResponse> generatePodcastTranslations({
    required String episodeId,
    required String sourceHash,
    String? title,
    required List<({String speaker, String text})> turns,
  }) async {
    final data = await client.request(
      '/api/rehearse/podcast/translations/generate',
      method: 'POST',
      body: _podcastTranslationsBody(
        episodeId: episodeId,
        sourceHash: sourceHash,
        title: title,
        turns: turns,
      ),
      overrideBase: AppConfig.rehearseApiBase,
      timeout: const Duration(seconds: 90),
    );
    return PodcastTranslationsResponse.fromJson(_asMap(data));
  }

  Future<PodcastClipStatus> requestPodcastClip(
    String text, {
    bool enqueue = false,
    Duration timeout = const Duration(seconds: 8),
  }) async {
    final data = await client.request(
      '/api/rehearse/podcast/clips',
      method: 'POST',
      body: {'text': text, if (enqueue) 'enqueue': true},
      overrideBase: AppConfig.rehearseApiBase,
      timeout: timeout,
    );
    return PodcastClipStatus.fromJson(_asMap(data));
  }

  Future<PodcastClipStatus> getPodcastClipStatus(String key) async {
    final data = await client.request(
      '/api/rehearse/podcast/clips/${Uri.encodeComponent(key)}',
      overrideBase: AppConfig.rehearseApiBase,
    );
    return PodcastClipStatus.fromJson(_asMap(data));
  }

  Future<Uint8List> loadPodcastPoster() => client.requestBytes(
        '/api/rehearse/podcast/poster',
        overrideBase: AppConfig.rehearseApiBase,
        timeout: const Duration(seconds: 15),
      );
}
