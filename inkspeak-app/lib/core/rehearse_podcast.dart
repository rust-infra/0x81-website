import 'dart:async';
import 'dart:convert';

import 'package:crypto/crypto.dart' as crypto;
import 'package:flutter/foundation.dart';

import '../data/rehearse_podcast_data.dart';
import 'models.dart';
import 'storage.dart';

class RehearsePodcastTurn {
  const RehearsePodcastTurn({required this.role, required this.content});

  final String role;
  final String content;
}

class RehearsePodcastEpisode {
  const RehearsePodcastEpisode({
    required this.id,
    required this.title,
    required this.lessonTitle,
    this.lessonChinese = '',
    required this.lessonNumber,
    required this.deck,
    required this.track,
    required this.coachName,
    required this.turns,
  });

  final String id;
  final String title;
  final String lessonTitle;
  final String lessonChinese;
  final int lessonNumber;
  final String deck;
  final String track;
  final String coachName;
  final List<RehearsePodcastTurn> turns;

  int get minutes => episodeMinutes(turns);
}

List<RehearsePodcastEpisode> buildRehearsePodcastEpisodes(String deck) {
  final out = <RehearsePodcastEpisode>[];
  for (final lesson in kRehearseLessonSeeds) {
    if (lesson.deck != deck) continue;
    for (final dialogue in lesson.dialogues) {
      if (dialogue.turns.isEmpty) continue;
      out.add(
        RehearsePodcastEpisode(
          id: dialogue.id,
          title: dialogue.title,
          lessonTitle: lesson.title,
          lessonChinese: lesson.chinese,
          lessonNumber: lesson.number,
          deck: lesson.deck,
          track: lesson.track,
          coachName: dialogue.coachName.isEmpty ? 'Coach' : dialogue.coachName,
          turns: dialogue.turns
              .map(
                (turn) => RehearsePodcastTurn(
                  role: turn.role,
                  content: turn.content,
                ),
              )
              .toList(),
        ),
      );
    }
  }
  return out;
}

int episodeMinutes(List<RehearsePodcastTurn> turns) {
  final words = turns.fold<int>(
    0,
    (count, turn) =>
        count +
        turn.content
            .split(RegExp(r'\s+'))
            .where((word) => word.isNotEmpty)
            .length,
  );
  return (words / 150).round().clamp(1, 9999);
}

/// Splits `Dialogue 1: New Colleague Introduction(新同事入职介绍)` into the
/// English title and its Chinese subtitle.
({String title, String? subtitle}) splitPodcastEpisodeTitle(String title) {
  final match = RegExp(
    r'^(.*?)\s*[（(]([^()（）]*[\u4e00-\u9fff][^()（）]*)[)）]\s*$',
  ).firstMatch(title);
  if (match == null) return (title: title, subtitle: null);
  final main = (match.group(1) ?? '').trim();
  final subtitle = (match.group(2) ?? '').trim();
  if (main.isEmpty || subtitle.isEmpty) return (title: title, subtitle: null);
  return (title: main, subtitle: subtitle);
}

List<String> episodeSourceLines(RehearsePodcastEpisode episode) =>
    episode.turns.map((turn) => turn.content).toList();

List<String> episodeSpeakers(RehearsePodcastEpisode episode) =>
    episode.turns.map((turn) => turn.role).toList();

/// Picks the text of lines to prefetch ahead of the current playback position:
/// the next [window] turns in the current episode, then (when autoplay is on)
/// the first turns of the following episodes until [window] entries are
/// collected. Starting from [turnIndex] means the current line is only
/// included when the player has not started speaking it yet (turn 0 with an
/// initial prefetch window).
List<String> upcomingPodcastPrefetchTexts(
  List<RehearsePodcastEpisode> episodes, {
  required int episodeIndex,
  required int turnIndex,
  int window = 6,
  bool autoplay = true,
}) {
  if (window <= 0 ||
      episodeIndex < 0 ||
      episodeIndex >= episodes.length) {
    return const [];
  }
  final out = <String>[];
  final current = episodes[episodeIndex];
  final start = turnIndex < 0 ? 0 : turnIndex;
  for (var i = start; i < current.turns.length && out.length < window; i++) {
    final text = current.turns[i].content.trim();
    if (text.isNotEmpty) out.add(text);
  }
  if (!autoplay) return out;
  for (var e = episodeIndex + 1;
      e < episodes.length && out.length < window;
      e++) {
    for (final turn in episodes[e].turns) {
      if (out.length >= window) break;
      final text = turn.content.trim();
      if (text.isNotEmpty) out.add(text);
    }
  }
  return out;
}

/// Must stay byte-identical to the backend `coach.SourceHash`:
/// trimmed lines each followed by a NUL byte, SHA-256 lowercase hex.
String podcastSourceHash(List<String> lines) {
  final bytes = <int>[];
  for (final line in lines) {
    bytes.addAll(utf8.encode(line.trim()));
    bytes.add(0);
  }
  return crypto.sha256.convert(bytes).toString();
}

List<({String speaker, String text})> episodeTranslationTurns(
  RehearsePodcastEpisode episode,
) =>
    [
      for (final turn in episode.turns)
        (speaker: turn.role, text: turn.content),
    ];

List<String> bundledEpisodeTranslations(String episodeId, int turnCount) {
  final out = List<String>.filled(turnCount, '');
  for (var i = 0; i < turnCount; i++) {
    out[i] = kRehearseEpisodeTranslations['$episodeId:$i'] ?? '';
  }
  return out;
}

List<String> indexPodcastTranslations(
  List<PodcastTranslationItem> items,
  int turnCount,
) {
  final out = List<String>.filled(turnCount, '');
  for (final item in items) {
    if (item.turnIndex >= 0 &&
        item.turnIndex < turnCount &&
        item.translation.isNotEmpty) {
      out[item.turnIndex] = item.translation;
    }
  }
  return out;
}

({int start, int length})? estimateWordRange(String text, double progress) {
  final matches = RegExp(r'\S+').allMatches(text).toList();
  if (matches.isEmpty) return null;
  final total =
      matches.fold<int>(0, (sum, match) => sum + match.group(0)!.length);
  final target = progress.clamp(0.0, 1.0) * total;
  var acc = 0;
  for (final match in matches) {
    acc += match.group(0)!.length;
    if (target <= acc || match == matches.last) {
      return (start: match.start, length: match.group(0)!.length);
    }
  }
  return null;
}

class RehearsePodcastProgress {
  const RehearsePodcastProgress({
    required this.episodeId,
    required this.episodeIndex,
    required this.turnIndex,
    required this.updatedAt,
  });

  final String episodeId;
  final int episodeIndex;
  final int turnIndex;
  final int updatedAt;

  factory RehearsePodcastProgress.fromJson(Map<String, dynamic> json) =>
      RehearsePodcastProgress(
        episodeId: '${json['episodeId'] ?? ''}',
        episodeIndex: (json['episodeIndex'] as num?)?.toInt() ?? 0,
        turnIndex: (json['turnIndex'] as num?)?.toInt() ?? 0,
        updatedAt: (json['updatedAt'] as num?)?.toInt() ?? 0,
      );

  Map<String, dynamic> toJson() => {
        'episodeId': episodeId,
        'episodeIndex': episodeIndex,
        'turnIndex': turnIndex,
        'updatedAt': updatedAt,
      };
}

String _progressKey(String deck) => 'podcast_progress:$deck';

Future<RehearsePodcastProgress?> loadRehearsePodcastProgress(
  String deck,
) async {
  final raw = await AppStorage.getJson(_progressKey(deck));
  if (raw is! Map) return null;
  final progress = RehearsePodcastProgress.fromJson(
    raw.map((key, value) => MapEntry(key.toString(), value)),
  );
  if (progress.episodeId.isEmpty ||
      progress.episodeIndex < 0 ||
      progress.turnIndex < 0) {
    return null;
  }
  return progress;
}

Future<void> saveRehearsePodcastProgress(
  String deck, {
  required String episodeId,
  required int episodeIndex,
  required int turnIndex,
}) =>
    AppStorage.setJson(
      _progressKey(deck),
      RehearsePodcastProgress(
        episodeId: episodeId,
        episodeIndex: episodeIndex,
        turnIndex: turnIndex,
        updatedAt: DateTime.now().millisecondsSinceEpoch,
      ).toJson(),
    );

double minimumSpeechMs(String text, double rate) {
  final value = (100 + text.length * 6) / (rate < 0.5 ? 0.5 : rate);
  return value < 1500 ? value : 1500;
}

typedef RehearsePodcastSpeak = Future<void> Function(
  String text,
  double rate,
  String role,
);

class RehearsePodcastPlayer extends ChangeNotifier {
  RehearsePodcastPlayer({
    required this.episodes,
    required this.onSpeak,
    required this.onStop,
    this.onError,
    int initialEpisodeIndex = 0,
    int initialTurnIndex = 0,
    double initialRate = 1.0,
    bool initialAutoplay = true,
    bool initialPauseEachLine = false,
    bool initialLoopLine = false,
  })  : episodeIndex = episodes.isEmpty
            ? 0
            : initialEpisodeIndex.clamp(0, episodes.length - 1),
        turnIndex = initialTurnIndex < 0 ? 0 : initialTurnIndex,
        _rate = initialRate,
        _autoplay = initialAutoplay,
        _pauseEachLine = initialPauseEachLine,
        _loopLine = initialLoopLine;

  final List<RehearsePodcastEpisode> episodes;
  final RehearsePodcastSpeak onSpeak;
  final Future<void> Function() onStop;
  final void Function(String code)? onError;

  int episodeIndex;
  int turnIndex;
  bool playing = false;
  bool finished = false;
  double _rate;
  bool _autoplay;
  bool _pauseEachLine;
  bool _loopLine;
  int _runId = 0;
  Timer? _timer;
  Completer<void>? _waitCompleter;

  double get rate => _rate;
  bool get autoplay => _autoplay;
  bool get pauseEachLine => _pauseEachLine;
  bool get loopLine => _loopLine;

  RehearsePodcastEpisode? get currentEpisode =>
      episodeIndex >= 0 && episodeIndex < episodes.length
          ? episodes[episodeIndex]
          : null;

  RehearsePodcastTurn? get currentTurn {
    final episode = currentEpisode;
    if (episode == null) return null;
    return turnIndex >= 0 && turnIndex < episode.turns.length
        ? episode.turns[turnIndex]
        : null;
  }

  void _clearTimer() {
    _timer?.cancel();
    _timer = null;
    final completer = _waitCompleter;
    _waitCompleter = null;
    if (completer != null && !completer.isCompleted) completer.complete();
  }

  Future<void> _wait(int ms) {
    final completer = Completer<void>();
    _waitCompleter = completer;
    _timer = Timer(Duration(milliseconds: ms), () {
      _timer = null;
      _waitCompleter = null;
      if (!completer.isCompleted) completer.complete();
    });
    return completer.future;
  }

  bool _advanceEpisode() {
    if (episodeIndex + 1 >= episodes.length) return false;
    episodeIndex += 1;
    turnIndex = 0;
    return true;
  }

  void _restart() {
    _runId += 1;
    _clearTimer();
    unawaited(onStop());
    finished = false;
    notifyListeners();
    if (!playing) return;
    final run = _runId;
    unawaited(_loop(run));
  }

  Future<void> _loop(int run) async {
    while (playing && run == _runId) {
      final current = currentEpisode;
      if (current == null || turnIndex >= current.turns.length) {
        if (_autoplay && _advanceEpisode()) {
          finished = false;
          notifyListeners();
          continue;
        }
        playing = false;
        finished = true;
        notifyListeners();
        return;
      }
      final turn = current.turns[turnIndex];
      notifyListeners();
      final turnRate = _rate;
      final startedAt = DateTime.now();
      try {
        await onSpeak(turn.content, turnRate, turn.role);
      } catch (_) {
        if (run == _runId) {
          playing = false;
          notifyListeners();
          onError?.call('speak-failed');
        }
        return;
      }
      if (run != _runId || !playing) return;
      if (turn.content.length >= 8 &&
          DateTime.now().difference(startedAt).inMilliseconds <
              minimumSpeechMs(turn.content, turnRate)) {
        playing = false;
        notifyListeners();
        onError?.call('speech-too-short');
        return;
      }
      await _wait(450);
      if (run != _runId || !playing) return;
      if (_loopLine) {
        notifyListeners();
        continue;
      }
      if (_pauseEachLine) {
        if (turnIndex + 1 < current.turns.length) {
          turnIndex += 1;
          playing = false;
          notifyListeners();
          return;
        }
        playing = false;
        finished = true;
        notifyListeners();
        return;
      }
      if (turnIndex + 1 < current.turns.length) {
        turnIndex += 1;
        notifyListeners();
        continue;
      }
      if (_autoplay && _advanceEpisode()) {
        finished = false;
        notifyListeners();
        continue;
      }
      playing = false;
      finished = true;
      notifyListeners();
      return;
    }
  }

  void play([int? nextEpisodeIndex]) {
    if (episodes.isEmpty) return;
    if (nextEpisodeIndex != null) {
      episodeIndex = nextEpisodeIndex.clamp(0, episodes.length - 1);
      turnIndex = 0;
    } else if (finished) {
      turnIndex = 0;
    }
    if (playing) return;
    finished = false;
    playing = true;
    _restart();
  }

  void pause() {
    if (!playing) return;
    playing = false;
    _runId += 1;
    _clearTimer();
    unawaited(onStop());
    notifyListeners();
  }

  void toggle() {
    if (playing) {
      pause();
    } else {
      play();
    }
  }

  void nextTurn() {
    final episode = currentEpisode;
    if (episode == null) return;
    if (turnIndex + 1 < episode.turns.length) {
      turnIndex += 1;
    } else if (episodeIndex + 1 < episodes.length) {
      episodeIndex += 1;
      turnIndex = 0;
    } else {
      playing = false;
      finished = true;
      _runId += 1;
      _clearTimer();
      unawaited(onStop());
      notifyListeners();
      return;
    }
    _restart();
  }

  void prevTurn() {
    if (turnIndex > 0) {
      turnIndex -= 1;
    } else if (episodeIndex > 0) {
      episodeIndex -= 1;
      final count = episodes[episodeIndex].turns.length;
      turnIndex = count > 0 ? count - 1 : 0;
    }
    _restart();
  }

  void nextEpisode() {
    if (!_advanceEpisode()) return;
    _restart();
  }

  void prevEpisode() {
    if (episodes.isEmpty) return;
    episodeIndex = (episodeIndex - 1).clamp(0, episodes.length - 1);
    turnIndex = 0;
    _restart();
  }

  void seek(int nextEpisodeIndex, int nextTurnIndex) {
    if (episodes.isEmpty) return;
    episodeIndex = nextEpisodeIndex.clamp(0, episodes.length - 1);
    final count = episodes[episodeIndex].turns.length;
    turnIndex = count == 0 ? 0 : nextTurnIndex.clamp(0, count - 1);
    finished = false;
    _restart();
  }

  void setRate(double value) {
    _rate = value;
    notifyListeners();
  }

  void setAutoplay(bool value) {
    _autoplay = value;
    notifyListeners();
  }

  void setPauseEachLine(bool value) {
    _pauseEachLine = value;
    if (value) {
      _loopLine = false;
      _autoplay = false;
    }
    notifyListeners();
  }

  void setLoopLine(bool value) {
    _loopLine = value;
    if (value) {
      _pauseEachLine = false;
      _autoplay = false;
    }
    notifyListeners();
  }

  @override
  void dispose() {
    _runId += 1;
    _clearTimer();
    unawaited(onStop());
    super.dispose();
  }
}
