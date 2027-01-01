String _str(dynamic value, [String fallback = '']) {
  if (value == null) return fallback;
  return value.toString();
}

String? _strOrNull(dynamic value) {
  if (value == null) return null;
  final text = value.toString();
  return text.isEmpty ? null : text;
}

int _int(dynamic value, [int fallback = 0]) {
  if (value is int) return value;
  if (value is num) return value.toInt();
  return int.tryParse('$value') ?? fallback;
}

double _double(dynamic value, [double fallback = 0]) {
  if (value is num) return value.toDouble();
  return double.tryParse('$value') ?? fallback;
}

int? _intOrNull(dynamic value) {
  if (value == null) return null;
  if (value is int) return value;
  if (value is num) return value.toInt();
  return int.tryParse('$value');
}

double? _doubleOrNull(dynamic value) {
  if (value == null) return null;
  if (value is num) return value.toDouble();
  return double.tryParse('$value');
}

bool _bool(dynamic value, [bool fallback = false]) {
  if (value is bool) return value;
  if (value is num) return value != 0;
  if (value is String) return value == 'true' || value == '1';
  return fallback;
}

Map<String, dynamic> _map(dynamic value) {
  if (value is Map<String, dynamic>) return value;
  if (value is Map) return value.map((k, v) => MapEntry(k.toString(), v));
  return <String, dynamic>{};
}

List<dynamic> _list(dynamic value) => value is List ? value : const <dynamic>[];

class CardExample {
  const CardExample({
    required this.id,
    required this.sentenceEn,
    required this.translationZh,
  });

  final String id;
  final String sentenceEn;
  final String translationZh;

  factory CardExample.fromJson(Map<String, dynamic> json) => CardExample(
        id: _str(json['id']),
        sentenceEn: _str(json['sentence_en']),
        translationZh: _str(json['translation_zh']),
      );

  Map<String, dynamic> toJson() => {
        if (id.isNotEmpty) 'id': id,
        'sentence_en': sentenceEn,
        'translation_zh': translationZh,
      };
}

class Deck {
  const Deck({
    required this.id,
    required this.ownerUserId,
    required this.name,
    required this.description,
    required this.color,
    required this.cardCount,
    required this.sortOrder,
    required this.isActive,
    required this.createdAt,
    required this.updatedAt,
    this.sourceKey,
  });

  final String id;
  final String ownerUserId;
  final String? sourceKey;
  final String name;
  final String description;
  final String? color;
  final int cardCount;
  final int sortOrder;
  final bool isActive;
  final String createdAt;
  final String updatedAt;

  bool get isSystem => ownerUserId == 'system';

  factory Deck.fromJson(Map<String, dynamic> json) => Deck(
        id: _str(json['id']),
        ownerUserId: _str(json['owner_user_id']),
        sourceKey: _strOrNull(json['source_key']),
        name: _str(json['name']),
        description: _str(json['description']),
        color: _strOrNull(json['color']),
        cardCount: _int(json['card_count']),
        sortOrder: _int(json['sort_order']),
        isActive: _bool(json['is_active'], true),
        createdAt: _str(json['created_at']),
        updatedAt: _str(json['updated_at']),
      );
}

class VocabCard {
  const VocabCard({
    required this.id,
    required this.deckId,
    required this.front,
    required this.back,
    required this.pronunciation,
    required this.tags,
    required this.examples,
    required this.createdAt,
    required this.updatedAt,
  });

  final String id;
  final String deckId;
  final String front;
  final String back;
  final String? pronunciation;
  final List<String> tags;
  final List<CardExample> examples;
  final String createdAt;
  final String updatedAt;

  factory VocabCard.fromJson(Map<String, dynamic> json) => VocabCard(
        id: _str(json['id']),
        deckId: _str(json['deck_id']),
        front: _str(json['front']),
        back: _str(json['back']),
        pronunciation: _strOrNull(json['pronunciation']),
        tags: _list(json['tags']).map(_str).where((e) => e.isNotEmpty).toList(),
        examples: _list(json['examples'])
            .map((e) => CardExample.fromJson(_map(e)))
            .toList(),
        createdAt: _str(json['created_at']),
        updatedAt: _str(json['updated_at']),
      );

  Map<String, dynamic> toJson() => {
        'id': id,
        'deck_id': deckId,
        'front': front,
        'back': back,
        'pronunciation': pronunciation,
        'tags': tags,
        'examples': examples.map((e) => e.toJson()).toList(),
        'created_at': createdAt,
        'updated_at': updatedAt,
      };
}

class CardProgress {
  const CardProgress({
    required this.id,
    required this.ownerUserId,
    required this.cardId,
    required this.srsStatus,
    required this.interval,
    required this.repetitions,
    required this.easeFactor,
    required this.dueDate,
    required this.lastReviewedAt,
    required this.createdAt,
    required this.updatedAt,
  });

  final String id;
  final String ownerUserId;
  final String cardId;
  final String srsStatus;
  final int interval;
  final int repetitions;
  final double easeFactor;
  final String dueDate;
  final String? lastReviewedAt;
  final String createdAt;
  final String updatedAt;

  factory CardProgress.fromJson(Map<String, dynamic> json) => CardProgress(
        id: _str(json['id']),
        ownerUserId: _str(json['owner_user_id']),
        cardId: _str(json['card_id']),
        srsStatus: _str(json['srs_status'], 'new'),
        interval: _int(json['interval']),
        repetitions: _int(json['repetitions']),
        easeFactor: _double(json['ease_factor'], 2.5),
        dueDate: _str(json['due_date']),
        lastReviewedAt: _strOrNull(json['last_reviewed_at']),
        createdAt: _str(json['created_at']),
        updatedAt: _str(json['updated_at']),
      );

  Map<String, dynamic> toJson() => {
        'id': id,
        'owner_user_id': ownerUserId,
        'card_id': cardId,
        'srs_status': srsStatus,
        'interval': interval,
        'repetitions': repetitions,
        'ease_factor': easeFactor,
        'due_date': dueDate,
        'last_reviewed_at': lastReviewedAt,
        'created_at': createdAt,
        'updated_at': updatedAt,
      };
}

class StudyCard {
  const StudyCard({required this.card, required this.progress});

  final VocabCard card;
  final CardProgress? progress;

  factory StudyCard.fromJson(Map<String, dynamic> json) => StudyCard(
        card: VocabCard.fromJson(_map(json['card'])),
        progress: json['progress'] == null
            ? null
            : CardProgress.fromJson(_map(json['progress'])),
      );

  Map<String, dynamic> toJson() => {
        'card': card.toJson(),
        'progress': progress?.toJson(),
      };
}

class StudyQueue {
  const StudyQueue({
    required this.cards,
    required this.dueCount,
    required this.newCount,
    required this.totalCards,
    required this.todayReviewed,
  });

  final List<StudyCard> cards;
  final int dueCount;
  final int newCount;
  final int totalCards;
  final int todayReviewed;

  static const empty = StudyQueue(
    cards: [],
    dueCount: 0,
    newCount: 0,
    totalCards: 0,
    todayReviewed: 0,
  );

  factory StudyQueue.fromJson(Map<String, dynamic> json) => StudyQueue(
        cards: _list(json['cards'])
            .map((e) => StudyCard.fromJson(_map(e)))
            .toList(),
        dueCount: _int(json['due_count']),
        newCount: _int(json['new_count']),
        totalCards: _int(json['total_cards']),
        todayReviewed: _int(json['today_reviewed']),
      );

  Map<String, dynamic> toJson() => {
        'cards': cards.map((e) => e.toJson()).toList(),
        'due_count': dueCount,
        'new_count': newCount,
        'total_cards': totalCards,
        'today_reviewed': todayReviewed,
      };
}

class User {
  const User({
    required this.id,
    required this.name,
    required this.email,
    required this.avatar,
    required this.provider,
  });

  final String id;
  final String name;
  final String email;
  final String avatar;
  final String provider;

  factory User.fromJson(Map<String, dynamic> json) => User(
        id: _str(json['id']),
        name: _str(json['name']),
        email: _str(json['email']),
        avatar: _str(json['avatar']),
        provider: _str(json['provider']),
      );

  Map<String, dynamic> toJson() => {
        'id': id,
        'name': name,
        'email': email,
        'avatar': avatar,
        'provider': provider,
      };
}

class UserSettings {
  const UserSettings({
    this.theme,
    this.language,
    this.speechProvider,
    this.speechVoice,
    this.speechZhVoice,
    this.speechModel,
    this.speechSpeed,
    this.autoPlay,
  });

  final String? theme;
  final String? language;
  final String? speechProvider;
  final String? speechVoice;
  final String? speechZhVoice;
  final String? speechModel;
  final double? speechSpeed;
  final bool? autoPlay;

  factory UserSettings.fromJson(Map<String, dynamic> json) => UserSettings(
        theme: _strOrNull(json['theme']),
        language: _strOrNull(json['language']),
        speechProvider: _strOrNull(json['speech_provider']),
        speechVoice: _strOrNull(json['speech_voice']),
        speechZhVoice: _strOrNull(json['speech_zh_voice']),
        speechModel: _strOrNull(json['speech_model']),
        speechSpeed: _doubleOrNull(json['speech_speed']),
        autoPlay: json['auto_play'] == null ? null : _bool(json['auto_play']),
      );

  Map<String, dynamic> toJson() => {
        if (theme != null) 'theme': theme,
        if (language != null) 'language': language,
        if (speechProvider != null) 'speech_provider': speechProvider,
        if (speechVoice != null) 'speech_voice': speechVoice,
        if (speechZhVoice != null) 'speech_zh_voice': speechZhVoice,
        if (speechModel != null) 'speech_model': speechModel,
        if (speechSpeed != null) 'speech_speed': speechSpeed,
        if (autoPlay != null) 'auto_play': autoPlay,
      };
}

class DailyTrendPoint {
  const DailyTrendPoint({
    required this.date,
    required this.reviews,
    required this.accuracy,
  });

  final String date;
  final int reviews;
  final double accuracy;

  factory DailyTrendPoint.fromJson(Map<String, dynamic> json) =>
      DailyTrendPoint(
        date: _str(json['date']),
        reviews: _int(json['reviews']),
        accuracy: _double(json['accuracy']),
      );

  Map<String, dynamic> toJson() => {
        'date': date,
        'reviews': reviews,
        'accuracy': accuracy,
      };
}

class TimedCaption {
  const TimedCaption({
    required this.startMs,
    required this.endMs,
    required this.text,
  });

  final int startMs;
  final int endMs;
  final String text;

  factory TimedCaption.fromJson(Map<String, dynamic> json) => TimedCaption(
        startMs: _int(json['start_ms']),
        endMs: _int(json['end_ms']),
        text: _str(json['text']),
      );

  Map<String, dynamic> toJson() => {
        'start_ms': startMs,
        'end_ms': endMs,
        'text': text,
      };
}

class PodcastResolved {
  const PodcastResolved({
    required this.videoId,
    required this.title,
    required this.channel,
    required this.durationSec,
    required this.thumbnail,
    required this.audioUrl,
    required this.captions,
  });

  final String videoId;
  final String title;
  final String? channel;
  final int? durationSec;
  final String? thumbnail;
  final String audioUrl;
  final List<TimedCaption> captions;

  factory PodcastResolved.fromJson(Map<String, dynamic> json) =>
      PodcastResolved(
        videoId: _str(json['video_id']),
        title: _str(json['title']),
        channel: _strOrNull(json['channel']),
        durationSec: _intOrNull(json['duration_sec']),
        thumbnail: _strOrNull(json['thumbnail']),
        audioUrl: _str(json['audio_url']),
        captions: _list(json['captions'])
            .map((e) => TimedCaption.fromJson(_map(e)))
            .toList(),
      );
}

class PodcastConfig {
  const PodcastConfig({
    required this.appEnabled,
    required this.webEnabled,
    required this.youtubeApiKey,
  });

  final bool appEnabled;
  final bool webEnabled;
  final String youtubeApiKey;

  static const disabled = PodcastConfig(
    appEnabled: false,
    webEnabled: false,
    youtubeApiKey: '',
  );

  factory PodcastConfig.fromJson(Map<String, dynamic> json) => PodcastConfig(
        appEnabled: _bool(json['app_enabled']),
        webEnabled: _bool(json['web_enabled']),
        youtubeApiKey: _str(json['youtube_api_key']),
      );
}

class AppRemoteConfig {
  const AppRemoteConfig({required this.podcast});

  final PodcastConfig podcast;

  static const fallback = AppRemoteConfig(podcast: PodcastConfig.disabled);

  factory AppRemoteConfig.fromJson(Map<String, dynamic> json) =>
      AppRemoteConfig(
        podcast: json['podcast'] == null
            ? PodcastConfig.disabled
            : PodcastConfig.fromJson(_map(json['podcast'])),
      );
}

// ==================== Coach ====================

class CoachPersona {
  const CoachPersona({
    required this.name,
    required this.role,
    required this.locale,
    required this.tone,
  });

  final String name;
  final String role;
  final String locale;
  final String tone;

  factory CoachPersona.fromJson(Map<String, dynamic> json) => CoachPersona(
        name: _str(json['name']),
        role: _str(json['role']),
        locale: _str(json['locale'], 'en-US'),
        tone: _str(json['tone'], 'friendly'),
      );

  Map<String, dynamic> toJson() => {
        'name': name,
        'role': role,
        'locale': locale,
        'tone': tone,
      };

  CoachPersona copyWith(
          {String? name, String? role, String? locale, String? tone}) =>
      CoachPersona(
        name: name ?? this.name,
        role: role ?? this.role,
        locale: locale ?? this.locale,
        tone: tone ?? this.tone,
      );
}

class CoachExpression {
  const CoachExpression({required this.en, required this.zh});

  final String en;
  final String zh;

  factory CoachExpression.fromJson(Map<String, dynamic> json) =>
      CoachExpression(
        en: _str(json['en']),
        zh: _str(json['zh']),
      );

  Map<String, dynamic> toJson() => {'en': en, 'zh': zh};
}

class CoachCorrection {
  const CoachCorrection({
    required this.original,
    required this.corrected,
    this.explanationZh,
  });

  final String original;
  final String corrected;
  final String? explanationZh;

  factory CoachCorrection.fromJson(Map<String, dynamic> json) =>
      CoachCorrection(
        original: _str(json['original']),
        corrected: _str(json['corrected']),
        explanationZh: _strOrNull(json['explanation_zh']),
      );

  Map<String, dynamic> toJson() => {
        'original': original,
        'corrected': corrected,
        if (explanationZh != null) 'explanation_zh': explanationZh,
      };
}

class CoachBetterPhrasing {
  const CoachBetterPhrasing({
    required this.original,
    required this.natural,
    this.noteZh,
  });

  final String original;
  final String natural;
  final String? noteZh;

  factory CoachBetterPhrasing.fromJson(Map<String, dynamic> json) =>
      CoachBetterPhrasing(
        original: _str(json['original']),
        natural: _str(json['natural']),
        noteZh: _strOrNull(json['note_zh']),
      );

  Map<String, dynamic> toJson() => {
        'original': original,
        'natural': natural,
        if (noteZh != null) 'note_zh': noteZh,
      };
}

class CoachFeedback {
  const CoachFeedback({
    required this.corrections,
    required this.betterPhrasing,
    required this.expressions,
  });

  final List<CoachCorrection> corrections;
  final CoachBetterPhrasing? betterPhrasing;
  final List<CoachExpression> expressions;

  factory CoachFeedback.fromJson(Map<String, dynamic> json) => CoachFeedback(
        corrections: _list(json['corrections'])
            .map((e) => CoachCorrection.fromJson(_map(e)))
            .toList(),
        betterPhrasing: json['better_phrasing'] == null
            ? null
            : CoachBetterPhrasing.fromJson(_map(json['better_phrasing'])),
        expressions: _list(json['expressions'])
            .map((e) => CoachExpression.fromJson(_map(e)))
            .toList(),
      );

  Map<String, dynamic> toJson() => {
        'corrections': corrections.map((e) => e.toJson()).toList(),
        'better_phrasing': betterPhrasing?.toJson(),
        'expressions': expressions.map((e) => e.toJson()).toList(),
      };
}

class CoachScenario {
  const CoachScenario({
    required this.id,
    required this.source,
    required this.category,
    required this.title,
    required this.description,
    required this.persona,
    required this.setting,
    required this.openingLine,
    this.openingLineZh,
    this.openingNextLines,
    required this.focusPoints,
    required this.difficulty,
    required this.maxTurns,
  });

  final String id;
  final String source;
  final String category;
  final String title;
  final String description;
  final CoachPersona persona;
  final String setting;
  final String openingLine;
  final String? openingLineZh;
  final List<CoachExpression>? openingNextLines;
  final List<String> focusPoints;
  final String difficulty;
  final int maxTurns;

  bool get isPreset => source == 'preset';

  factory CoachScenario.fromJson(Map<String, dynamic> json) => CoachScenario(
        id: _str(json['id']),
        source: _str(json['source'], 'preset'),
        category: _str(json['category'], 'daily'),
        title: _str(json['title']),
        description: _str(json['description']),
        persona: CoachPersona.fromJson(_map(json['persona'])),
        setting: _str(json['setting'], 'meeting'),
        openingLine: _str(json['opening_line']),
        openingLineZh: _strOrNull(json['opening_line_zh']),
        openingNextLines: json['opening_next_lines'] == null
            ? null
            : _list(json['opening_next_lines'])
                .map((e) => CoachExpression.fromJson(_map(e)))
                .toList(),
        focusPoints: _list(json['focus_points'])
            .map(_str)
            .where((e) => e.isNotEmpty)
            .toList(),
        difficulty: _str(json['difficulty'], 'core'),
        maxTurns: _int(json['max_turns'], 10),
      );

  Map<String, dynamic> toJson() => {
        'id': id,
        'source': source,
        'category': category,
        'title': title,
        'description': description,
        'persona': persona.toJson(),
        'setting': setting,
        'opening_line': openingLine,
        if (openingLineZh != null) 'opening_line_zh': openingLineZh,
        if (openingNextLines != null)
          'opening_next_lines':
              openingNextLines!.map((e) => e.toJson()).toList(),
        'focus_points': focusPoints,
        'difficulty': difficulty,
        'max_turns': maxTurns,
      };

  CoachScenario copyWith({
    String? id,
    String? source,
    String? category,
    String? title,
    String? description,
    CoachPersona? persona,
    String? setting,
    String? openingLine,
    String? openingLineZh,
    List<CoachExpression>? openingNextLines,
    List<String>? focusPoints,
    String? difficulty,
    int? maxTurns,
  }) =>
      CoachScenario(
        id: id ?? this.id,
        source: source ?? this.source,
        category: category ?? this.category,
        title: title ?? this.title,
        description: description ?? this.description,
        persona: persona ?? this.persona,
        setting: setting ?? this.setting,
        openingLine: openingLine ?? this.openingLine,
        openingLineZh: openingLineZh ?? this.openingLineZh,
        openingNextLines: openingNextLines ?? this.openingNextLines,
        focusPoints: focusPoints ?? this.focusPoints,
        difficulty: difficulty ?? this.difficulty,
        maxTurns: maxTurns ?? this.maxTurns,
      );
}

class CoachTurn {
  const CoachTurn({required this.role, required this.content});

  final String role;
  final String content;

  factory CoachTurn.fromJson(Map<String, dynamic> json) => CoachTurn(
        role: _str(json['role']),
        content: _str(json['content']),
      );

  Map<String, dynamic> toJson() => {'role': role, 'content': content};
}

class CoachSessionTurn extends CoachTurn {
  const CoachSessionTurn({
    required super.role,
    required super.content,
    this.id,
    this.feedback,
    this.matchedSuggestion,
    this.contentZh,
    this.nextLines,
  });

  final String? id;
  final CoachFeedback? feedback;
  final CoachExpression? matchedSuggestion;
  final String? contentZh;
  final List<CoachExpression>? nextLines;

  String get stableId => id ?? '$role-${content.hashCode}';

  factory CoachSessionTurn.fromJson(Map<String, dynamic> json) =>
      CoachSessionTurn(
        role: _str(json['role']),
        content: _str(json['content']),
        id: _strOrNull(json['id']),
        feedback: json['feedback'] == null
            ? null
            : CoachFeedback.fromJson(_map(json['feedback'])),
        matchedSuggestion: json['matched_suggestion'] == null
            ? null
            : CoachExpression.fromJson(_map(json['matched_suggestion'])),
        contentZh: _strOrNull(json['content_zh']),
        nextLines: json['next_lines'] == null
            ? null
            : _list(json['next_lines'])
                .map((e) => CoachExpression.fromJson(_map(e)))
                .toList(),
      );

  @override
  Map<String, dynamic> toJson() => {
        'role': role,
        'content': content,
        if (id != null) 'id': id,
        if (feedback != null) 'feedback': feedback!.toJson(),
        if (matchedSuggestion != null)
          'matched_suggestion': matchedSuggestion!.toJson(),
        if (contentZh != null) 'content_zh': contentZh,
        if (nextLines != null)
          'next_lines': nextLines!.map((e) => e.toJson()).toList(),
      };
}

class CoachQuotaStatus {
  const CoachQuotaStatus({
    required this.limit,
    required this.used,
    required this.remaining,
    required this.resetsAt,
    required this.enabled,
    required this.llmConfigured,
    required this.sttConfigured,
    required this.ttsConfigured,
  });

  final int limit;
  final int used;
  final int? remaining;
  final String resetsAt;
  final bool enabled;
  final bool llmConfigured;

  /// 服务端是否已配置语音识别（管理端阿里云百炼 key）。
  /// 为 true 时录音走 `POST /api/coach/transcribe`，否则回退系统识别。
  final bool sttConfigured;

  /// 服务端是否已配置语音合成（管理端阿里云百炼 TTS）。
  /// 为 true 时 `SpeechService` 会走 `POST /api/coach/tts`。
  final bool ttsConfigured;

  factory CoachQuotaStatus.fromJson(Map<String, dynamic> json) =>
      CoachQuotaStatus(
        limit: _int(json['limit']),
        used: _int(json['used']),
        remaining: _intOrNull(json['remaining']),
        resetsAt: _str(json['resets_at']),
        enabled: _bool(json['enabled'], true),
        llmConfigured: _bool(json['llm_configured'], true),
        sttConfigured: _bool(json['stt_configured'], false),
        ttsConfigured: _bool(json['tts_configured'], false),
      );

  Map<String, dynamic> toJson() => {
        'limit': limit,
        'used': used,
        'remaining': remaining,
        'resets_at': resetsAt,
        'enabled': enabled,
        'llm_configured': llmConfigured,
        'stt_configured': sttConfigured,
        'tts_configured': ttsConfigured,
      };
}

class CoachTurnResponse {
  const CoachTurnResponse({
    required this.reply,
    required this.replyZh,
    required this.mood,
    required this.turnIndex,
    required this.limitReached,
    required this.feedback,
    required this.nextLines,
  });

  final String reply;
  final String? replyZh;
  final String mood;
  final int turnIndex;
  final bool limitReached;
  final CoachFeedback? feedback;
  final List<CoachExpression> nextLines;

  factory CoachTurnResponse.fromJson(Map<String, dynamic> json) =>
      CoachTurnResponse(
        reply: _str(json['reply']),
        replyZh: _strOrNull(json['reply_zh']),
        mood: _str(json['mood'], 'neutral'),
        turnIndex: _int(json['turn_index']),
        limitReached: _bool(json['limit_reached']),
        feedback: json['feedback'] == null
            ? null
            : CoachFeedback.fromJson(_map(json['feedback'])),
        nextLines: _list(json['next_lines'])
            .map((e) => CoachExpression.fromJson(_map(e)))
            .toList(),
      );
}

class CoachSummaryStats {
  const CoachSummaryStats({
    required this.turns,
    required this.userChars,
    required this.corrections,
  });

  final int turns;
  final int userChars;
  final int corrections;

  factory CoachSummaryStats.fromJson(Map<String, dynamic> json) =>
      CoachSummaryStats(
        turns: _int(json['turns']),
        userChars: _int(json['user_chars']),
        corrections: _int(json['corrections']),
      );

  Map<String, dynamic> toJson() => {
        'turns': turns,
        'user_chars': userChars,
        'corrections': corrections,
      };
}

class InterviewFeedback {
  const InterviewFeedback({
    required this.starStructure,
    required this.quantifiedImpact,
    required this.weakSpots,
  });

  final String starStructure;
  final String quantifiedImpact;
  final List<String> weakSpots;

  factory InterviewFeedback.fromJson(Map<String, dynamic> json) =>
      InterviewFeedback(
        starStructure: _str(json['star_structure']),
        quantifiedImpact: _str(json['quantified_impact']),
        weakSpots: _list(json['weak_spots']).map(_str).toList(),
      );

  Map<String, dynamic> toJson() => {
        'star_structure': starStructure,
        'quantified_impact': quantifiedImpact,
        'weak_spots': weakSpots,
      };
}

class CoachSummaryResponse {
  const CoachSummaryResponse({
    required this.overallZh,
    required this.overallEn,
    required this.strengths,
    required this.improvements,
    required this.expressions,
    required this.stats,
    this.interviewFeedback,
  });

  final String overallZh;
  final String overallEn;
  final List<String> strengths;
  final List<String> improvements;
  final List<CoachExpression> expressions;
  final CoachSummaryStats stats;
  final InterviewFeedback? interviewFeedback;

  factory CoachSummaryResponse.fromJson(Map<String, dynamic> json) =>
      CoachSummaryResponse(
        overallZh: _str(json['overall_zh']),
        overallEn: _str(json['overall_en']),
        strengths: _list(json['strengths']).map(_str).toList(),
        improvements: _list(json['improvements']).map(_str).toList(),
        expressions: _list(json['expressions'])
            .map((e) => CoachExpression.fromJson(_map(e)))
            .toList(),
        stats: CoachSummaryStats.fromJson(_map(json['stats'])),
        interviewFeedback: json['interview_feedback'] == null
            ? null
            : InterviewFeedback.fromJson(_map(json['interview_feedback'])),
      );

  Map<String, dynamic> toJson() => {
        'overall_zh': overallZh,
        'overall_en': overallEn,
        'strengths': strengths,
        'improvements': improvements,
        'expressions': expressions.map((e) => e.toJson()).toList(),
        'stats': stats.toJson(),
        if (interviewFeedback != null)
          'interview_feedback': interviewFeedback!.toJson(),
      };
}

class CoachHistoryRecord {
  const CoachHistoryRecord({
    required this.id,
    required this.scenarioId,
    required this.scenarioTitle,
    required this.summary,
    required this.durationSeconds,
    required this.createdAt,
    required this.updatedAt,
  });

  final String id;
  final String scenarioId;
  final String scenarioTitle;
  final CoachSummaryResponse summary;
  final int durationSeconds;
  final String createdAt;
  final String updatedAt;

  factory CoachHistoryRecord.fromJson(Map<String, dynamic> json) =>
      CoachHistoryRecord(
        id: _str(json['id']),
        scenarioId: _str(json['scenario_id']),
        scenarioTitle: _str(json['scenario_title']),
        summary: CoachSummaryResponse.fromJson(_map(json['summary'])),
        durationSeconds: _int(json['duration_seconds']),
        createdAt: _str(json['created_at']),
        updatedAt: _str(json['updated_at']),
      );

  Map<String, dynamic> toJson() => {
        'id': id,
        'scenario_id': scenarioId,
        'scenario_title': scenarioTitle,
        'summary': summary.toJson(),
        'duration_seconds': durationSeconds,
        'created_at': createdAt,
        'updated_at': updatedAt,
      };
}

class CoachSessionDraft {
  const CoachSessionDraft({
    required this.scenarioId,
    required this.history,
    this.pendingText,
    required this.turnIndex,
    required this.mode,
    required this.startedAt,
    required this.savedAt,
  });

  final String scenarioId;
  final List<CoachSessionTurn> history;
  final String? pendingText;
  final int turnIndex;
  final String mode;
  final int startedAt;
  final int savedAt;

  factory CoachSessionDraft.fromJson(Map<String, dynamic> json) =>
      CoachSessionDraft(
        scenarioId: _str(json['scenario_id']),
        history: _list(json['history'])
            .map((e) => CoachSessionTurn.fromJson(_map(e)))
            .toList(),
        pendingText: _strOrNull(json['pending_text']),
        turnIndex: _int(json['turn_index']),
        mode: _str(json['mode'], 'feedback'),
        startedAt: _int(json['started_at']),
        savedAt: _int(json['saved_at']),
      );

  Map<String, dynamic> toJson() => {
        'scenario_id': scenarioId,
        'history': history.map((e) => e.toJson()).toList(),
        if (pendingText != null && pendingText!.isNotEmpty)
          'pending_text': pendingText,
        'turn_index': turnIndex,
        'mode': mode,
        'started_at': startedAt,
        'saved_at': savedAt,
      };
}

class InterviewContext {
  const InterviewContext({required this.kind, required this.profile});

  final String kind;
  final String profile;

  Map<String, dynamic> toJson() => {'kind': kind, 'profile': profile};
}

class InterviewTextResult {
  const InterviewTextResult({
    required this.text,
    required this.charCount,
    required this.likelyScanned,
    required this.source,
  });

  final String text;
  final int charCount;
  final bool likelyScanned;
  final String source;

  factory InterviewTextResult.fromJson(Map<String, dynamic> json) =>
      InterviewTextResult(
        text: _str(json['text']),
        charCount: _int(json['char_count']),
        likelyScanned: _bool(json['likely_scanned']),
        source: _str(json['source']),
      );
}

class InterviewProfileRecord {
  const InterviewProfileRecord({
    required this.id,
    required this.kind,
    required this.profile,
    required this.updatedAt,
  });

  final String id;
  final String kind;
  final String profile;
  final String updatedAt;

  factory InterviewProfileRecord.fromJson(Map<String, dynamic> json) =>
      InterviewProfileRecord(
        id: _str(json['id']),
        kind: _str(json['kind']),
        profile: _str(json['profile']),
        updatedAt: _str(json['updated_at']),
      );

  Map<String, dynamic> toJson() => {
        'id': id,
        'kind': kind,
        'profile': profile,
        'updated_at': updatedAt,
      };
}

class CoachPrefs {
  const CoachPrefs({
    this.defaultMode = 'feedback',
    this.accentPreference = 'en-US',
    this.autoPlay = true,
    this.coachVoice = 'global',
  });

  final String defaultMode;
  final String accentPreference;
  final bool autoPlay;

  /// `'global'` follows the app TTS voice; `'male'` / `'female'` picks a
  /// gender-matched coach voice for the active TTS provider.
  final String coachVoice;

  factory CoachPrefs.fromJson(Map<String, dynamic> json) => CoachPrefs(
        defaultMode: _str(json['default_mode'], 'feedback'),
        accentPreference: _str(json['accent_preference'], 'en-US'),
        autoPlay: _bool(json['auto_play'], true),
        coachVoice: _str(json['coach_voice'], 'global'),
      );

  Map<String, dynamic> toJson() => {
        'default_mode': defaultMode,
        'accent_preference': accentPreference,
        'auto_play': autoPlay,
        'coach_voice': coachVoice,
      };

  CoachPrefs copyWith({
    String? defaultMode,
    String? accentPreference,
    bool? autoPlay,
    String? coachVoice,
  }) =>
      CoachPrefs(
        defaultMode: defaultMode ?? this.defaultMode,
        accentPreference: accentPreference ?? this.accentPreference,
        autoPlay: autoPlay ?? this.autoPlay,
        coachVoice: coachVoice ?? this.coachVoice,
      );
}

// ==================== Rehearse podcast ====================

class PodcastClipStatus {
  const PodcastClipStatus({
    required this.key,
    required this.status,
    this.url,
    this.error,
    this.queuePosition,
    this.version,
  });

  final String key;
  final String status;
  final String? url;
  final String? error;
  final int? queuePosition;
  final String? version;

  factory PodcastClipStatus.fromJson(Map<String, dynamic> json) =>
      PodcastClipStatus(
        key: _str(json['key']),
        status: _str(json['status'], 'missing'),
        url: _strOrNull(json['url']),
        error: _strOrNull(json['error']),
        queuePosition: _intOrNull(json['queuePosition']),
        version: _strOrNull(json['version']),
      );
}

class PodcastTranslationItem {
  const PodcastTranslationItem({
    required this.turnIndex,
    required this.speaker,
    required this.sourceText,
    required this.translation,
  });

  final int turnIndex;
  final String speaker;
  final String sourceText;
  final String translation;

  factory PodcastTranslationItem.fromJson(Map<String, dynamic> json) =>
      PodcastTranslationItem(
        turnIndex: _int(json['turn_index']),
        speaker: _str(json['speaker']),
        sourceText: _str(json['source_text']),
        translation: _str(json['translation']),
      );
}

class PodcastTranslationsResponse {
  const PodcastTranslationsResponse({
    required this.episodeId,
    required this.sourceHash,
    required this.translations,
    required this.cached,
  });

  final String episodeId;
  final String sourceHash;
  final List<PodcastTranslationItem> translations;
  final bool cached;

  factory PodcastTranslationsResponse.fromJson(Map<String, dynamic> json) =>
      PodcastTranslationsResponse(
        episodeId: _str(json['episode_id']),
        sourceHash: _str(json['source_hash']),
        translations: _list(json['translations'])
            .map((e) => PodcastTranslationItem.fromJson(_map(e)))
            .toList(),
        cached: _bool(json['cached']),
      );
}
