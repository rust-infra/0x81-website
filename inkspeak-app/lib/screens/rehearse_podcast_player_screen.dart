import 'dart:async';
import 'dart:math' as math;
import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import 'package:provider/provider.dart';
import 'package:video_player/video_player.dart';

import '../core/api.dart';
import '../core/config.dart';
import '../core/context_ext.dart';
import '../core/controllers.dart';
import '../core/i18n.dart';
import '../core/podcast_playback_policy.dart';
import '../core/podcast_prefs.dart';
import '../core/rehearse_podcast.dart';
import '../core/speech_service.dart';
import '../widgets/common.dart';
import '../core/native_tts.dart';
import '../widgets/cozy_avatar.dart';
import '../widgets/home_diorama.dart';
import '../widgets/rehearse_podcast_settings_sheet.dart';

class RehearsePodcastPlayerScreen extends StatefulWidget {
  const RehearsePodcastPlayerScreen({
    super.key,
    required this.deck,
    this.episodeId,
    this.initialTurn = 0,
  });

  final String deck;
  final String? episodeId;
  final int initialTurn;

  @override
  State<RehearsePodcastPlayerScreen> createState() =>
      _RehearsePodcastPlayerScreenState();
}

class _RehearsePodcastPlayerScreenState
    extends State<RehearsePodcastPlayerScreen> {
  late final List<RehearsePodcastEpisode> _episodes;
  late final RehearsePodcastPlayer _player;
  final _scrollController = ScrollController();
  final Map<int, GlobalKey> _turnKeys = {};

  bool _stageOpen = false;
  bool _following = true;
  bool _started = false;
  bool _transportVisible = true;
  bool _transportPinned = false;
  bool _manualPinned = false;
  bool _synthesizing = false;
  Timer? _synthRevealTimer;
  double _stageDragDy = 0;
  double _transportDragDy = 0;
  bool _translationEnabled = true;
  PodcastPrefs _prefs = PodcastPrefs.defaults;
  bool _translationMissing = false;
  bool _translatingEpisode = false;
  bool _generating = false;
  bool _disposed = false;
  List<String> _translations = const [];
  String? _translationEpisodeId;
  int _activeTurnIndex = 0;
  ({int start, int length})? _wordRange;
  int _wordRangeTurn = -1;
  int _speakSeq = 0;
  Timer? _wordTimer;
  Completer<void>? _clipCompleter;
  VideoPlayerController? _videoController;
  Uint8List? _posterBytes;
  String? _lastEpisodeId;
  int _lastTurnIndex = -1;
  int _scrollSeq = 0;
  static const int _podcastPrefetchWindow = 6;

  @override
  void initState() {
    super.initState();
    _episodes = buildRehearsePodcastEpisodes(widget.deck);
    var initialIndex = 0;
    if (widget.episodeId != null) {
      final index =
          _episodes.indexWhere((episode) => episode.id == widget.episodeId);
      if (index >= 0) initialIndex = index;
    }
    final initialTurns =
        _episodes.isEmpty ? 0 : _episodes[initialIndex].turns.length;
    final initialTurn =
        initialTurns == 0 ? 0 : widget.initialTurn.clamp(0, initialTurns - 1);
    _player = RehearsePodcastPlayer(
      episodes: _episodes,
      initialEpisodeIndex: initialIndex,
      initialTurnIndex: initialTurn,
      onSpeak: _speakTurn,
      onStop: _stopPlayback,
      onError: _onPlayerError,
    );
    _lastEpisodeId = _player.currentEpisode?.id;
    _lastTurnIndex = _player.turnIndex;
    _activeTurnIndex = _player.turnIndex;
    _player.addListener(_onPlayerChanged);
    SpeechService.instance.setNativeControlCallback(_onNativeControl);
    unawaited(_bootstrap());
    _loadPoster();
    final episode = _player.currentEpisode;
    if (episode != null) unawaited(_ensureTranslations(episode));
    final firstTurn = _player.currentTurn;
    if (firstTurn != null) {
      unawaited(_prefetchUpcoming(replace: true));
    }
  }

  void _onNativeControl(bool paused) {
    if (_disposed || !mounted) return;
    if (paused) {
      if (_player.playing) _player.pause();
    } else if (!_player.playing && !_player.finished) {
      _player.play();
    }
  }

  @override
  void dispose() {
    _disposed = true;
    SpeechService.instance.setNativeControlCallback(null);
    unawaited(NativeTts().clearNowPlaying());
    _scrollSeq += 1;
    _player.removeListener(_onPlayerChanged);
    _cancelWordTimer();
    _synthRevealTimer?.cancel();
    final clipCompleter = _clipCompleter;
    _clipCompleter = null;
    if (clipCompleter != null && !clipCompleter.isCompleted) {
      clipCompleter.complete();
    }
    unawaited(_disposeVideo());
    _player.dispose();
    unawaited(SpeechService.instance.stopSpeaking());
    _scrollController.dispose();
    super.dispose();
  }

  Future<void> _bootstrap() async {
    final prefs = await PodcastPrefsStore.load();
    if (_disposed) return;
    _prefs = prefs;
    if (!prefs.translationEnabled) {
      setState(() => _translationEnabled = false);
    }
    applyPodcastPrefsToPlayer(_player, prefs);
    if (_disposed || _episodes.isEmpty) return;
    final startIndex = _player.episodeIndex;
    if (_player.turnIndex > 0) {
      _player.seek(startIndex, _player.turnIndex);
      _player.play();
    } else {
      _player.play(startIndex);
    }
  }

  Future<void> _loadPoster() async {
    final token = context.read<AuthController>().token;
    if (token == null || token.isEmpty) return;
    try {
      final bytes = await context.read<InkApi>().loadPodcastPoster();
      if (!_disposed && mounted && bytes.isNotEmpty) {
        setState(() => _posterBytes = bytes);
      }
    } catch (_) {
      // Poster is optional; fall back to the fox avatar artwork.
    }
  }

  void _onPlayerChanged() {
    if (!mounted || _disposed) return;
    final player = _player;
    final episode = player.currentEpisode;
    final episodeChanged = episode?.id != _lastEpisodeId;
    final turnChanged = player.turnIndex != _lastTurnIndex;
    if (player.playing) _started = true;
    final visibility = nextPodcastTransportVisibility(
      playing: player.playing,
      autoplay: player.autoplay,
      manualPinned: _manualPinned,
      userPinned: _transportPinned,
      started: _started,
    );
    setState(() {
      if (visibility == PodcastTransportVisibility.show) {
        _transportVisible = true;
      }
      if (visibility == PodcastTransportVisibility.hide) {
        _transportVisible = false;
      }
      _activeTurnIndex = player.turnIndex;
      if (turnChanged) {
        _wordRange = null;
        _wordRangeTurn = -1;
      }
      if (episodeChanged) {
        _following = true;
        _wordRange = null;
        _wordRangeTurn = -1;
      }
    });
    if (episodeChanged) {
      _lastEpisodeId = episode?.id;
      _cancelWordTimer();
      unawaited(_disposeVideo());
      if (episode != null) unawaited(_ensureTranslations(episode));
    }
    _lastTurnIndex = player.turnIndex;
    if ((episodeChanged || turnChanged) && _following) {
      _scheduleScrollToActive();
    }
    if (_started || player.playing || player.finished) {
      if (episode != null && episode.id.isNotEmpty) {
        unawaited(
          saveRehearsePodcastProgress(
            widget.deck,
            episodeId: episode.id,
            episodeIndex: player.episodeIndex,
            turnIndex: player.finished ? 0 : player.turnIndex,
          ),
        );
      }
    }
    if (player.finished && !player.playing) {
      _cancelWordTimer();
      unawaited(_disposeVideo());
      unawaited(SpeechService.instance.stopSpeaking());
      unawaited(NativeTts().clearNowPlaying());
    }
  }

  Future<void> _ensureTranslations(RehearsePodcastEpisode episode) async {
    if (_translationEpisodeId == episode.id) return;
    _translationEpisodeId = episode.id;
    final bundled = bundledEpisodeTranslations(
      episode.id,
      episode.turns.length,
    );
    final bundledCount = bundled.where((line) => line.isNotEmpty).length;
    if (!mounted) return;
    setState(() {
      _translations = bundled;
      _translationMissing = false;
      _translatingEpisode = false;
    });
    if (bundledCount >= episode.turns.length) return;
    final lines = episodeSourceLines(episode);
    try {
      final result = await context.read<InkApi>().getPodcastTranslations(
            episodeId: episode.id,
            sourceHash: podcastSourceHash(lines),
            title: episode.title,
            turns: episodeTranslationTurns(episode),
          );
      if (!mounted || _translationEpisodeId != episode.id) return;
      final merged = [
        ...bundled,
      ];
      for (final item in result.translations) {
        if (item.turnIndex >= 0 &&
            item.turnIndex < merged.length &&
            item.translation.isNotEmpty) {
          merged[item.turnIndex] = item.translation;
        }
      }
      if (merged.every((line) => line.isEmpty)) {
        setState(() {
          _translations = List.filled(episode.turns.length, '');
          _translationMissing = true;
        });
        return;
      }
      setState(() {
        _translations = merged;
        _translationMissing = false;
      });
    } catch (_) {
      if (!mounted || _translationEpisodeId != episode.id) return;
      if (bundledCount == 0) {
        setState(() => _translationMissing = true);
      }
    }
  }

  Future<void> _generateTranslations() async {
    final episode = _player.currentEpisode;
    if (episode == null || _translatingEpisode) return;
    setState(() => _translatingEpisode = true);
    final lines = episodeSourceLines(episode);
    try {
      final result = await context.read<InkApi>().generatePodcastTranslations(
            episodeId: episode.id,
            sourceHash: podcastSourceHash(lines),
            title: episode.title,
            turns: episodeTranslationTurns(episode),
          );
      if (!mounted || _player.currentEpisode?.id != episode.id) return;
      setState(() {
        _translations = indexPodcastTranslations(
          result.translations,
          episode.turns.length,
        );
        _translationMissing = false;
      });
      showToast(context, tr('podcastTranscriptReady'));
    } catch (_) {
      if (mounted) showToast(context, tr('podcastTranscriptFailed'));
    } finally {
      if (mounted) setState(() => _translatingEpisode = false);
    }
  }

  Future<void> _generateEpisode() async {
    final episode = _player.currentEpisode;
    if (episode == null || _generating) return;
    setState(() => _generating = true);
    try {
      await Future.wait(
        episode.turns.map(
          (turn) => context.read<InkApi>().requestPodcastClip(
                turn.content,
                enqueue: true,
                timeout: const Duration(seconds: 15),
              ),
        ),
      );
      if (mounted) showToast(context, tr('podcastGenerateQueued'));
    } catch (_) {
      if (mounted) showToast(context, tr('podcastGenerateFailed'));
    } finally {
      if (mounted) setState(() => _generating = false);
    }
  }

  void _onPlayerError(String code) {
    if (!mounted) return;
    if (code == 'speak-failed' || code == 'speech-too-short') {
      showToast(context, tr('podcastAudioUnavailable'));
    }
  }

  void _cancelWordTimer() {
    _wordTimer?.cancel();
    _wordTimer = null;
  }

  /// 等待 TTS 合成时显示「合成中…」。延迟 250ms 再显示，避免命中预取缓存时闪一下。
  void _beginSynthesizing(int seq) {
    _synthRevealTimer?.cancel();
    _synthRevealTimer = Timer(const Duration(milliseconds: 250), () {
      if (_disposed || !mounted || seq != _speakSeq) return;
      if (!_synthesizing) setState(() => _synthesizing = true);
    });
  }

  void _endSynthesizing() {
    _synthRevealTimer?.cancel();
    _synthRevealTimer = null;
    if (!_synthesizing) return;
    if (mounted && !_disposed) {
      setState(() => _synthesizing = false);
    } else {
      _synthesizing = false;
    }
  }

  void _startWordTimer(String text, double rate, int turnIndex, int seq) {
    _cancelWordTimer();
    final words = text
        .trim()
        .split(RegExp(r'\s+'))
        .where((word) => word.isNotEmpty)
        .length;
    final durationMs =
        ((math.max(2.5, words / 2.5) + 0.45) / math.max(rate, 0.5) * 1000);
    final watch = Stopwatch()..start();
    _wordTimer = Timer.periodic(const Duration(milliseconds: 110), (_) {
      if (_disposed || seq != _speakSeq) {
        _cancelWordTimer();
        return;
      }
      final progress = (watch.elapsedMilliseconds / durationMs).clamp(0.0, 1.0);
      if (!mounted) return;
      setState(() {
        _wordRangeTurn = turnIndex;
        _wordRange = estimateWordRange(text, progress);
      });
    });
  }

  void _startClipWordTimer(
    VideoPlayerController controller,
    String text,
    int turnIndex,
    int seq,
  ) {
    _cancelWordTimer();
    _wordTimer = Timer.periodic(const Duration(milliseconds: 100), (_) {
      if (_disposed || seq != _speakSeq) {
        _cancelWordTimer();
        return;
      }
      final value = controller.value;
      final durationMs = value.duration.inMilliseconds;
      if (durationMs <= 0) return;
      final progress =
          (value.position.inMilliseconds / durationMs).clamp(0.0, 1.0);
      if (!mounted) return;
      setState(() {
        _wordRangeTurn = turnIndex;
        _wordRange = estimateWordRange(text, progress);
      });
    });
  }

  Future<void> _disposeVideo() async {
    final controller = _videoController;
    _videoController = null;
    if (controller == null) return;
    try {
      await controller.pause();
    } catch (_) {}
    try {
      await controller.dispose();
    } catch (_) {}
  }

  Future<void> _stopPlayback() async {
    _speakSeq += 1;
    _cancelWordTimer();
    _endSynthesizing();
    final clipCompleter = _clipCompleter;
    _clipCompleter = null;
    if (clipCompleter != null && !clipCompleter.isCompleted) {
      clipCompleter.complete();
    }
    await _disposeVideo();
    await SpeechService.instance.stopSpeaking();
    if (!_disposed && mounted) {
      setState(() {
        _wordRange = null;
        _wordRangeTurn = -1;
      });
    }
  }

  Future<bool> _playClipSource(
    PodcastClipSource source,
    double rate,
    String text,
    int turnIndex,
    int seq,
  ) async {
    VideoPlayerController? controller;
    try {
      controller = VideoPlayerController.networkUrl(
        Uri.parse(source.uri),
        httpHeaders: source.headers,
      );
      await controller.initialize().timeout(const Duration(seconds: 8));
      if (_disposed || seq != _speakSeq) {
        await controller.dispose();
        return true;
      }
      await controller.setLooping(false);
      await controller.setPlaybackSpeed(rate);
      if (!mounted) {
        await controller.dispose();
        return true;
      }
      setState(() => _videoController = controller);
      final completer = Completer<void>();
      _clipCompleter = completer;
      void listener() {
        if (completer.isCompleted) return;
        final value = controller!.value;
        if (value.hasError) {
          completer.complete();
          return;
        }
        if (value.isCompleted ||
            (value.duration > Duration.zero &&
                !value.isPlaying &&
                value.position >= value.duration)) {
          completer.complete();
        }
      }

      controller.addListener(listener);
      await controller.play();
      _startClipWordTimer(controller, text, turnIndex, seq);
      await completer.future.timeout(
        const Duration(minutes: 3),
        onTimeout: () {},
      );
      _clipCompleter = null;
      _cancelWordTimer();
      if (seq == _speakSeq) {
        await _disposeVideo();
      } else {
        try {
          await controller.dispose();
        } catch (_) {}
      }
      return true;
    } catch (_) {
      _clipCompleter = null;
      _cancelWordTimer();
      try {
        await controller?.dispose();
      } catch (_) {}
      if (mounted && seq == _speakSeq && _videoController == controller) {
        setState(() => _videoController = null);
      }
      return false;
    }
  }

  Future<void> _speakTurn(String text, double rate, String role) async {
    final seq = ++_speakSeq;
    final episode = _player.currentEpisode;
    final turnIndex = _player.turnIndex;
    if (episode == null) return;
    unawaited(_prefetchUpcoming());
    if (mounted) {
      setState(() {
        _activeTurnIndex = turnIndex;
        _wordRange = null;
        _wordRangeTurn = turnIndex;
      });
    }
    final api = context.read<InkApi>();
    final token = context.read<AuthController>().token;
    if (token != null && token.trim().isNotEmpty) {
      try {
        final initial = await api.requestPodcastClip(
          text,
          timeout: const Duration(seconds: 3),
        );
        if (seq != _speakSeq) return;
        final clip = await waitForPodcastClip(
          initial: initial,
          status: (clipKey) => api.getPodcastClipStatus(clipKey),
        );
        if (seq != _speakSeq) return;
        final source = resolvePodcastClipSource(
          clip,
          token,
          AppConfig.rehearseApiBase,
        );
        if (source != null) {
          final played = await _playClipSource(
            source,
            rate,
            text,
            turnIndex,
            seq,
          );
          if (seq != _speakSeq) return;
          if (played) return;
        }
      } catch (_) {
        // Digital human clip unavailable: fall through to TTS.
      }
    }
    if (seq != _speakSeq) return;
    await _disposeVideo();
    if (seq != _speakSeq) return;
    final voiceId = await SpeechService.instance.pickPodcastVoice(role);
    if (seq != _speakSeq) return;
    final nowPlaying = podcastNowPlayingMetadata(
      episode,
      hostName: tr('podcastAnchorName'),
      turnIndex: turnIndex,
      rate: rate,
    ).toMap();
    _beginSynthesizing(seq);
    try {
      await SpeechService.instance.speak(
        text,
        language: 'en-US',
        rate: rate,
        voiceId: voiceId,
        nowPlaying: nowPlaying,
        onStart: () {
          if (_disposed || !mounted || seq != _speakSeq) return;
          _endSynthesizing();
          _startWordTimer(text, rate, turnIndex, seq);
        },
      );
    } finally {
      _endSynthesizing();
      if (seq == _speakSeq) _cancelWordTimer();
    }
  }

  /// 当前句播放期间预取后续若干句（含下一集开头），避免句间等待 TTS 合成。
  /// 每次调用会丢弃尚未开始的旧预取任务，让队列始终跟随当前位置。
  Future<void> _prefetchUpcoming({bool replace = true}) {
    final texts = upcomingPodcastPrefetchTexts(
      _player.episodes,
      episodeIndex: _player.episodeIndex,
      turnIndex: _player.turnIndex,
      window: _podcastPrefetchWindow,
      autoplay: _player.autoplay,
    );
    if (texts.isEmpty) return Future<void>.value();
    return SpeechService.instance.prefetchSpeechBatch(
      texts,
      language: 'en-US',
      replace: replace,
    );
  }

  void _seekToTurn(int index) {
    final episode = _player.currentEpisode;
    if (episode == null) return;
    setState(() {
      _manualPinned = true;
      _transportVisible = true;
      _following = true;
    });
    _player.seek(_player.episodeIndex, index);
    if (!_player.playing) _player.play();
  }

  void _scheduleScrollToActive() {
    _scrollSeq += 1;
    final seq = _scrollSeq;
    Future<void>.delayed(const Duration(milliseconds: 220), () {
      if (_disposed || !mounted || !_following || seq != _scrollSeq) return;
      _scrollToActive();
    });
  }

  void _scrollToActive() {
    final key = _turnKeys[_player.turnIndex];
    final targetContext = key?.currentContext;
    if (targetContext == null) return;
    Scrollable.ensureVisible(
      targetContext,
      alignment: 0.42,
      duration: const Duration(milliseconds: 240),
      curve: Curves.easeOut,
    );
  }

  void _resumeFollowing() {
    setState(() => _following = true);
    _scrollToActive();
  }

  static const double _collapseDragThreshold = 24;

  void _onStageDragStart(DragStartDetails _) => _stageDragDy = 0;

  void _onStageDragUpdate(DragUpdateDetails details) {
    _stageDragDy += details.primaryDelta ?? 0;
  }

  void _onStageDragEnd(DragEndDetails _) {
    final dy = _stageDragDy;
    _stageDragDy = 0;
    if (_stageOpen && dy > _collapseDragThreshold) {
      setState(() => _stageOpen = false);
    } else if (!_stageOpen && dy < -_collapseDragThreshold) {
      setState(() => _stageOpen = true);
    }
  }

  void _onStageDragCancel() => _stageDragDy = 0;

  void _onTransportDragStart(DragStartDetails _) => _transportDragDy = 0;

  void _onTransportDragUpdate(DragUpdateDetails details) {
    _transportDragDy += details.primaryDelta ?? 0;
  }

  void _onTransportDragEnd(DragEndDetails _) {
    final dy = _transportDragDy;
    _transportDragDy = 0;
    if (_transportVisible && dy > _collapseDragThreshold) {
      setState(() {
        _transportPinned = true;
        _transportVisible = false;
      });
    } else if (!_transportVisible && dy < -_collapseDragThreshold) {
      setState(() {
        _transportPinned = true;
        _transportVisible = true;
      });
    }
  }

  void _onTransportDragCancel() => _transportDragDy = 0;

  void _cycleQuickSpeed() {
    const speeds = [0.75, 1.0, 1.25, 1.5];
    var index =
        speeds.indexWhere((value) => (value - _player.rate).abs() < 0.01);
    if (index < 0) index = -1;
    final next = speeds[(index + 1) % speeds.length];
    _player.setRate(next);
    _player.seek(_player.episodeIndex, _player.turnIndex);
    _updatePrefs((prefs) => prefs.withRate(next));
  }

  void _updatePrefs(PodcastPrefs Function(PodcastPrefs current) change) {
    _prefs = change(_prefs);
    unawaited(PodcastPrefsStore.save(_prefs));
  }

  void _changeTranslation(bool value) {
    setState(() => _translationEnabled = value);
    _updatePrefs((prefs) => prefs.withTranslationEnabled(value));
  }

  void _openSettings() {
    showModalBottomSheet<void>(
      context: context,
      isScrollControlled: true,
      backgroundColor: Colors.transparent,
      builder: (_) => _PodcastSettingsLauncher(
        player: _player,
        translationEnabled: _translationEnabled,
        onTranslationChanged: _changeTranslation,
        onGenerateEpisode: _generateEpisode,
        onAutoplayOff: () {
          if (!mounted) return;
          setState(() {
            _manualPinned = false;
            _transportVisible = true;
          });
        },
        onAutoplayChanged: (value) =>
            _updatePrefs((prefs) => prefs.withAutoplay(value)),
        onPauseEachLineChanged: (value) =>
            _updatePrefs((prefs) => prefs.withPauseEachLine(value)),
        onLoopLineChanged: (value) =>
            _updatePrefs((prefs) => prefs.withLoopLine(value)),
        onRateChange: (rate, restart) {
          _player.setRate(rate);
          _updatePrefs((prefs) => prefs.withRate(rate));
          if (restart && _player.playing) {
            _player.seek(_player.episodeIndex, _player.turnIndex);
          }
        },
      ),
    );
  }

  String _speakerLabel(
          RehearsePodcastEpisode episode, RehearsePodcastTurn turn) =>
      turn.role == 'user'
          ? tr('podcastYou')
          : (episode.coachName.isEmpty
              ? tr('podcastCoach')
              : episode.coachName);

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final episode = _player.currentEpisode;
    if (episode == null) {
      return Scaffold(
        backgroundColor: c.paper,
        body: Stack(
          children: [
            const Positioned.fill(child: HomeBackdrop()),
            SafeArea(
              child: Column(
                children: [
                  ScreenHeader(
                    title: tr('podcastTitle'),
                    showBack: true,
                    onBack: () => Navigator.of(context).maybePop(),
                  ),
                  Expanded(child: EmptyHint(tr('podcastEmpty'))),
                ],
              ),
            ),
          ],
        ),
      );
    }
    final titleParts = splitPodcastEpisodeTitle(episode.title);
    final turn = _player.currentTurn;
    final activeTranslation =
        _translationEnabled && _activeTurnIndex < _translations.length
            ? _translations[_activeTurnIndex]
            : '';
    final modeBadge = _player.loopLine
        ? tr('podcastLoop')
        : _player.pauseEachLine
            ? tr('podcastShadowing')
            : null;

    return Scaffold(
      backgroundColor: c.paper,
      body: Stack(
        children: [
          const Positioned.fill(child: HomeBackdrop()),
          SafeArea(
            child: LayoutBuilder(
              builder: (context, constraints) => Column(
                children: [
                  ScreenHeader(
                    title: tr('podcastTitle'),
                    showBack: true,
                    onBack: () => Navigator.of(context).maybePop(),
                  ),
                  Padding(
                    padding: const EdgeInsets.fromLTRB(18, 0, 18, 8),
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Row(
                          children: [
                            Container(
                              padding: const EdgeInsets.symmetric(
                                horizontal: 7,
                                vertical: 3,
                              ),
                              decoration: BoxDecoration(
                                color: c.amberSoft,
                                borderRadius: BorderRadius.circular(8),
                              ),
                              child: Text(
                                'Lesson ${episode.lessonNumber}',
                                style: TextStyle(
                                  fontSize: 10,
                                  fontWeight: FontWeight.w900,
                                  letterSpacing: 0.2,
                                  color: c.amberDeep,
                                ),
                              ),
                            ),
                            const SizedBox(width: 7),
                            Expanded(
                              child: Text(
                                episode.lessonTitle,
                                maxLines: 1,
                                overflow: TextOverflow.ellipsis,
                                style: TextStyle(
                                  fontSize: 11.5,
                                  fontWeight: FontWeight.w700,
                                  color: c.inkMuted,
                                ),
                              ),
                            ),
                            if (modeBadge != null)
                              Container(
                                margin: const EdgeInsets.only(left: 6),
                                padding: const EdgeInsets.symmetric(
                                  horizontal: 8,
                                  vertical: 3,
                                ),
                                decoration: BoxDecoration(
                                  color: c.accentSoft,
                                  borderRadius: BorderRadius.circular(999),
                                ),
                                child: Text(
                                  modeBadge,
                                  style: TextStyle(
                                    fontSize: 10,
                                    fontWeight: FontWeight.w800,
                                    color: c.accentDeep,
                                  ),
                                ),
                              ),
                            Padding(
                              padding: const EdgeInsets.only(left: 8),
                              child: Text(
                                '~${episode.minutes} min',
                                style: TextStyle(
                                  fontSize: 10.5,
                                  fontWeight: FontWeight.w700,
                                  color: c.inkMuted,
                                ),
                              ),
                            ),
                          ],
                        ),
                        const SizedBox(height: 6),
                        Text(
                          titleParts.title,
                          maxLines: 2,
                          overflow: TextOverflow.ellipsis,
                          style: TextStyle(
                            fontSize: 17,
                            height: 1.25,
                            fontWeight: FontWeight.w800,
                            color: c.ink,
                          ),
                        ),
                        if (titleParts.subtitle != null)
                          Padding(
                            padding: const EdgeInsets.only(top: 3),
                            child: Text(
                              titleParts.subtitle!,
                              maxLines: 1,
                              overflow: TextOverflow.ellipsis,
                              style: TextStyle(
                                fontSize: 11.5,
                                fontWeight: FontWeight.w600,
                                color: c.inkMuted,
                              ),
                            ),
                          ),
                      ],
                    ),
                  ),
                  Padding(
                    padding: const EdgeInsets.fromLTRB(16, 0, 16, 6),
                    child: _buildStage(episode, constraints.maxHeight),
                  ),
                  if (_translationEnabled && _translationMissing)
                    Padding(
                      padding: const EdgeInsets.fromLTRB(18, 0, 18, 6),
                      child: Container(
                        padding: const EdgeInsets.fromLTRB(10, 5, 6, 5),
                        decoration: BoxDecoration(
                          color: c.accentSoft,
                          borderRadius: BorderRadius.circular(12),
                          border: Border.all(color: c.cardBorder),
                        ),
                        child: Row(
                          children: [
                            Expanded(
                              child: Text(
                                tr('podcastTranscriptMissing'),
                                style: TextStyle(
                                  fontSize: 11.5,
                                  height: 1.35,
                                  color: c.inkLight,
                                ),
                              ),
                            ),
                            GestureDetector(
                              onTap: _translatingEpisode
                                  ? null
                                  : _generateTranslations,
                              child: Container(
                                padding: const EdgeInsets.symmetric(
                                  horizontal: 10,
                                  vertical: 4,
                                ),
                                decoration: BoxDecoration(
                                  borderRadius: BorderRadius.circular(999),
                                  border: Border.all(color: c.border),
                                ),
                                child: Text(
                                  _translatingEpisode
                                      ? tr('podcastTranslating')
                                      : tr('podcastTranscriptGenerate'),
                                  style: TextStyle(
                                    fontSize: 11.5,
                                    fontWeight: FontWeight.w700,
                                    color: c.accentDeep,
                                  ),
                                ),
                              ),
                            ),
                          ],
                        ),
                      ),
                    ),
                  Padding(
                    padding: const EdgeInsets.fromLTRB(20, 2, 20, 6),
                    child: _buildProgressRow(episode),
                  ),
                  _stageOpen
                      ? Expanded(
                          child: _buildStudio(episode, turn, activeTranslation),
                        )
                      : _buildTranscript(episode),
                  _buildTransport(episode, titleParts.title),
                ],
              ),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildStage(RehearsePodcastEpisode episode, double availableHeight) {
    final c = context.ink;
    final baseAvatarWidth =
        math.min(190.0, MediaQuery.of(context).size.width * 0.46);
    final stageBudget = (availableHeight * 0.34).clamp(184.0, 292.0);
    final avatarWidth = math.min(
      baseAvatarWidth,
      math.max(96.0, (stageBudget - 62) * 0.75),
    );
    final stageHeight = avatarWidth * 4 / 3;
    final haloSize = avatarWidth * 0.9;
    final videoActive =
        _videoController != null && _videoController!.value.isInitialized;

    final collapsed = Container(
      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 8),
      decoration: BoxDecoration(
        borderRadius: BorderRadius.circular(20),
        gradient: LinearGradient(
          begin: Alignment.topLeft,
          end: Alignment.bottomRight,
          colors: [
            Color.alphaBlend(c.amberSoft, c.card),
            c.card,
          ],
        ),
        border: Border.all(color: c.cardBorder),
        boxShadow: [
          BoxShadow(
            color: c.shadow.withOpacity(c.shadowOpacity * 0.35),
            blurRadius: 12,
            offset: const Offset(0, 5),
          ),
        ],
      ),
      child: Row(
        children: [
          Expanded(
            child: GestureDetector(
              behavior: HitTestBehavior.opaque,
              onTap: () => setState(() => _stageOpen = true),
              child: Row(
                children: [
                  const FoxAvatar(size: 34, showHeadset: true),
                  const SizedBox(width: 8),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Row(
                          children: [
                            _LiveDot(on: _player.playing),
                            const SizedBox(width: 5),
                            Text(
                              _synthesizing
                                  ? tr('podcastSynthesizing')
                                  : (_player.playing
                                      ? tr('podcastOnAir')
                                      : tr('podcastStandby')),
                              style: TextStyle(
                                fontSize: 9,
                                fontWeight: FontWeight.w800,
                                letterSpacing: 0.5,
                                color: _synthesizing || _player.playing
                                    ? c.accentDeep
                                    : c.inkMuted,
                              ),
                            ),
                            Text(
                              ' · ${tr('podcastAnchorRole')}',
                              style: TextStyle(
                                fontSize: 10.5,
                                color: c.inkMuted,
                              ),
                            ),
                          ],
                        ),
                        Text(
                          tr('podcastAnchorName'),
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: TextStyle(
                            fontSize: 13,
                            fontWeight: FontWeight.w800,
                            color: c.ink,
                          ),
                        ),
                      ],
                    ),
                  ),
                ],
              ),
            ),
          ),
          GestureDetector(
            onTap: _openSettings,
            child: Container(
              width: 32,
              height: 32,
              alignment: Alignment.center,
              decoration: BoxDecoration(
                color: c.cardAlt,
                shape: BoxShape.circle,
                border: Border.all(color: c.cardBorder),
              ),
              child: Icon(Icons.tune_rounded, size: 16, color: c.inkLight),
            ),
          ),
        ],
      ),
    );

    final expanded = Container(
      width: double.infinity,
      padding: const EdgeInsets.fromLTRB(12, 10, 12, 12),
      decoration: BoxDecoration(
        borderRadius: BorderRadius.circular(22),
        gradient: LinearGradient(
          begin: Alignment.topLeft,
          end: Alignment.bottomRight,
          colors: [
            Color.alphaBlend(c.amberSoft, c.card),
            c.card,
          ],
        ),
        border: Border.all(color: c.cardBorder),
        boxShadow: [
          BoxShadow(
            color: c.shadow.withOpacity(c.shadowOpacity * 0.35),
            blurRadius: 14,
            offset: const Offset(0, 6),
          ),
        ],
      ),
      child: Stack(
        children: [
          GestureDetector(
            behavior: HitTestBehavior.opaque,
            onTap: () => setState(() => _stageOpen = false),
            child: Column(
              children: [
                SizedBox(
                  width: avatarWidth * 1.12,
                  height: stageHeight,
                  child: Stack(
                    alignment: Alignment.center,
                    children: [
                      Container(
                        width: haloSize,
                        height: haloSize,
                        decoration: BoxDecoration(
                          color: c.accentSoft,
                          shape: BoxShape.circle,
                        ),
                      ),
                      ClipRRect(
                        borderRadius: BorderRadius.circular(22),
                        child: SizedBox(
                          width: avatarWidth,
                          height: stageHeight,
                          child: videoActive
                              ? FittedBox(
                                  fit: BoxFit.cover,
                                  clipBehavior: Clip.hardEdge,
                                  child: SizedBox(
                                    width: _videoController!.value.size.width,
                                    height: _videoController!.value.size.height,
                                    child: VideoPlayer(_videoController!),
                                  ),
                                )
                              : _posterBytes != null
                                  ? Image.memory(
                                      _posterBytes!,
                                      fit: BoxFit.cover,
                                      gaplessPlayback: true,
                                    )
                                  : Center(
                                      child: FoxAvatar(
                                        size: avatarWidth * 0.82,
                                        showHeadset: true,
                                      ),
                                    ),
                        ),
                      ),
                    ],
                  ),
                ),
                const SizedBox(height: 4),
                Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    _LiveDot(on: _player.playing),
                    const SizedBox(width: 5),
                    Text(
                      _synthesizing
                          ? tr('podcastSynthesizing')
                          : (_player.playing
                              ? tr('podcastOnAir')
                              : tr('podcastStandby')),
                      style: TextStyle(
                        fontSize: 9,
                        fontWeight: FontWeight.w800,
                        letterSpacing: 0.5,
                        color: _synthesizing || _player.playing
                            ? c.accentDeep
                            : c.inkMuted,
                      ),
                    ),
                    Text(
                      ' · ${tr('podcastAnchorRole')}',
                      style: TextStyle(fontSize: 10.5, color: c.inkMuted),
                    ),
                  ],
                ),
                const SizedBox(height: 2),
                Text(
                  tr('podcastAnchorName'),
                  style: TextStyle(
                    fontSize: 17,
                    fontWeight: FontWeight.w800,
                    color: c.ink,
                  ),
                ),
              ],
            ),
          ),
          Positioned(
            top: 0,
            right: 0,
            child: GestureDetector(
              onTap: _openSettings,
              child: Container(
                width: 32,
                height: 32,
                alignment: Alignment.center,
                decoration: BoxDecoration(
                  color: c.cardAlt,
                  shape: BoxShape.circle,
                  border: Border.all(color: c.cardBorder),
                ),
                child: Icon(Icons.tune_rounded, size: 16, color: c.inkMuted),
              ),
            ),
          ),
        ],
      ),
    );

    return GestureDetector(
      behavior: HitTestBehavior.opaque,
      onVerticalDragStart: _onStageDragStart,
      onVerticalDragUpdate: _onStageDragUpdate,
      onVerticalDragEnd: _onStageDragEnd,
      onVerticalDragCancel: _onStageDragCancel,
      child: AnimatedSize(
        duration: const Duration(milliseconds: 300),
        curve: Curves.easeOutCubic,
        alignment: Alignment.topCenter,
        child: _stageOpen ? expanded : collapsed,
      ),
    );
  }

  Widget _buildProgressRow(RehearsePodcastEpisode episode) {
    final c = context.ink;
    final total = episode.turns.length;
    final progress = total == 0 ? 0.0 : (_player.turnIndex + 1) / total;
    return Row(
      children: [
        Expanded(
          child: Semantics(
            label: tr('podcastProgressLabel'),
            value: tr('podcastLinePosition', {
              'current': _player.turnIndex + 1,
              'total': total,
            }),
            child: LayoutBuilder(
              builder: (context, constraints) {
                final width = constraints.maxWidth;
                void seekAt(double dx) {
                  if (total == 0 || width <= 0) return;
                  final ratio = (dx / width).clamp(0.0, 1.0);
                  final index = math.min(total - 1, (ratio * total).floor());
                  _seekToTurn(index);
                }

                return GestureDetector(
                  behavior: HitTestBehavior.opaque,
                  onTapDown: (details) => seekAt(details.localPosition.dx),
                  onHorizontalDragUpdate: (details) =>
                      seekAt(details.localPosition.dx),
                  child: SizedBox(
                    height: 22,
                    child: Stack(
                      alignment: Alignment.centerLeft,
                      children: [
                        Container(
                          height: 4,
                          decoration: BoxDecoration(
                            color: c.border,
                            borderRadius: BorderRadius.circular(2),
                          ),
                        ),
                        FractionallySizedBox(
                          widthFactor: progress,
                          child: Container(
                            height: 4,
                            decoration: BoxDecoration(
                              color: c.accent,
                              borderRadius: BorderRadius.circular(2),
                            ),
                          ),
                        ),
                        Positioned(
                          left: (width * progress - 5)
                              .clamp(0.0, math.max(0.0, width - 10)),
                          child: Container(
                            width: 10,
                            height: 10,
                            decoration: BoxDecoration(
                              color: c.accent,
                              shape: BoxShape.circle,
                              border: Border.all(color: c.card, width: 1.5),
                            ),
                          ),
                        ),
                      ],
                    ),
                  ),
                );
              },
            ),
          ),
        ),
        const SizedBox(width: 10),
        Text(
          tr('podcastLinePosition', {
            'current': _player.turnIndex + 1,
            'total': total,
          }),
          style: TextStyle(
            fontSize: 10,
            fontWeight: FontWeight.w700,
            color: c.inkMuted,
          ),
        ),
      ],
    );
  }

  Widget _buildStudio(
    RehearsePodcastEpisode episode,
    RehearsePodcastTurn? turn,
    String translation,
  ) {
    final c = context.ink;
    return Padding(
      padding: const EdgeInsets.fromLTRB(20, 10, 20, 6),
      child: Column(
        children: [
          Expanded(
            child: LayoutBuilder(
              builder: (context, constraints) {
                return SingleChildScrollView(
                  padding: const EdgeInsets.symmetric(vertical: 2),
                  child: ConstrainedBox(
                    constraints: BoxConstraints(
                      minHeight: math.max(0, constraints.maxHeight - 4),
                    ),
                    child: Center(
                      child: GestureDetector(
                        onTap: () => _seekToTurn(_player.turnIndex),
                        child: Container(
                          width: double.infinity,
                          padding: const EdgeInsets.symmetric(
                            horizontal: 16,
                            vertical: 14,
                          ),
                          decoration: BoxDecoration(
                            color: Color.alphaBlend(c.accentSoft, c.card),
                            borderRadius: BorderRadius.circular(20),
                            border: Border.all(color: c.accent, width: 1.2),
                          ),
                          child: Column(
                            mainAxisSize: MainAxisSize.min,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              Text(
                                turn == null
                                    ? ''
                                    : _speakerLabel(episode, turn),
                                style: TextStyle(
                                  fontSize: 10.5,
                                  fontWeight: FontWeight.w800,
                                  letterSpacing: 0.4,
                                  color: c.accentDeep,
                                ),
                              ),
                              const SizedBox(height: 6),
                              Text(
                                turn?.content ?? '',
                                style: TextStyle(
                                  fontSize: 15,
                                  height: 1.4,
                                  color: c.ink,
                                ),
                              ),
                              if (translation.isNotEmpty) ...[
                                const SizedBox(height: 6),
                                Text(
                                  translation,
                                  style: TextStyle(
                                    fontSize: 12,
                                    height: 1.45,
                                    color: c.inkMuted,
                                  ),
                                ),
                              ],
                            ],
                          ),
                        ),
                      ),
                    ),
                  ),
                );
              },
            ),
          ),
          const SizedBox(height: 6),
          Row(
            mainAxisAlignment: MainAxisAlignment.center,
            children: [
              _StudioAction(
                label: tr('podcastReplayLine'),
                onTap: () => _seekToTurn(_player.turnIndex),
              ),
              const SizedBox(width: 8),
              _StudioAction(
                label: tr('podcastFullTranscript'),
                onTap: () {
                  setState(() => _stageOpen = false);
                  if (_following) _scheduleScrollToActive();
                },
              ),
            ],
          ),
        ],
      ),
    );
  }

  Widget _buildTranscript(RehearsePodcastEpisode episode) {
    final c = context.ink;
    return Expanded(
      child: Stack(
        children: [
          NotificationListener<UserScrollNotification>(
            onNotification: (notification) {
              if (notification.direction != ScrollDirection.idle &&
                  _following) {
                setState(() => _following = false);
              }
              return false;
            },
            child: ListView(
              controller: _scrollController,
              padding: EdgeInsets.fromLTRB(
                16,
                8,
                16,
                math.max(64, MediaQuery.of(context).size.height * 0.22),
              ),
              children: [
                for (var index = 0; index < episode.turns.length; index++)
                  KeyedSubtree(
                    key: _turnKeys.putIfAbsent(index, GlobalKey.new),
                    child: _PodcastChatTurn(
                      index: index,
                      role: episode.turns[index].role,
                      speaker: _speakerLabel(episode, episode.turns[index]),
                      content: episode.turns[index].content,
                      active: index == _player.turnIndex,
                      highlight: _wordRangeTurn == index ? _wordRange : null,
                      translation:
                          _translationEnabled && index < _translations.length
                              ? _translations[index]
                              : null,
                      youLabel: tr('podcastYou'),
                      onTap: () => _seekToTurn(index),
                    ),
                  ),
              ],
            ),
          ),
          if (!_following)
            Positioned(
              left: 0,
              right: 0,
              bottom: 10,
              child: Center(
                child: GestureDetector(
                  onTap: _resumeFollowing,
                  child: Container(
                    padding: const EdgeInsets.symmetric(
                      horizontal: 14,
                      vertical: 7,
                    ),
                    decoration: BoxDecoration(
                      color: c.card,
                      borderRadius: BorderRadius.circular(999),
                      border: Border.all(color: c.cardBorder),
                      boxShadow: [
                        BoxShadow(
                          color: c.shadow.withOpacity(c.shadowOpacity * 0.6),
                          blurRadius: 12,
                          offset: const Offset(0, 4),
                        ),
                      ],
                    ),
                    child: Text(
                      tr('podcastBackToCurrent'),
                      style: TextStyle(
                        fontSize: 12,
                        fontWeight: FontWeight.w800,
                        color: c.ink,
                      ),
                    ),
                  ),
                ),
              ),
            ),
          if (_player.finished && _following && !_player.playing)
            Positioned(
              left: 0,
              right: 0,
              bottom: 10,
              child: Center(
                child: GestureDetector(
                  onTap: () {
                    setState(() => _following = true);
                    _player.play();
                  },
                  child: Container(
                    padding: const EdgeInsets.symmetric(
                      horizontal: 18,
                      vertical: 8,
                    ),
                    decoration: BoxDecoration(
                      color: c.card,
                      borderRadius: BorderRadius.circular(999),
                      border: Border.all(color: c.cardBorder),
                    ),
                    child: Text(
                      tr('podcastReplay'),
                      style: TextStyle(
                        fontSize: 12.5,
                        fontWeight: FontWeight.w800,
                        color: c.ink,
                      ),
                    ),
                  ),
                ),
              ),
            ),
        ],
      ),
    );
  }

  Widget _buildTransport(
    RehearsePodcastEpisode episode,
    String title,
  ) {
    final c = context.ink;
    final modeLabel = _player.loopLine
        ? ' · ${tr('podcastLoop')}'
        : _player.pauseEachLine
            ? ' · ${tr('podcastShadowing')}'
            : '';
    final position = tr('podcastLinePosition', {
      'current': _player.turnIndex + 1,
      'total': episode.turns.length,
    });
    final synthLabel = _synthesizing ? ' · ${tr('podcastSynthesizing')}' : '';

    final expanded = Column(
      children: [
        GestureDetector(
          behavior: HitTestBehavior.opaque,
          onTap: () => setState(() {
            _transportPinned = true;
            _transportVisible = false;
          }),
          child: Padding(
            padding: const EdgeInsets.only(top: 6, bottom: 2),
            child: Container(
              width: 36,
              height: 3,
              decoration: BoxDecoration(
                color: c.border,
                borderRadius: BorderRadius.circular(2),
              ),
            ),
          ),
        ),
        Padding(
          padding: const EdgeInsets.fromLTRB(12, 0, 12, 4),
          child: Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              _TransportControl(
                icon: Icons.skip_previous_rounded,
                tooltip: tr('podcastPrevEpisode'),
                onTap: () {
                  setState(() => _following = true);
                  _player.prevEpisode();
                },
              ),
              _TransportControl(
                icon: Icons.keyboard_double_arrow_left_rounded,
                tooltip: tr('podcastPrevLine'),
                onTap: () {
                  setState(() => _following = true);
                  _player.prevTurn();
                },
              ),
              GestureDetector(
                onTap: () {
                  setState(() {
                    _manualPinned = true;
                    _transportVisible = true;
                    _following = true;
                  });
                  _player.toggle();
                },
                child: Container(
                  width: 44,
                  height: 44,
                  alignment: Alignment.center,
                  decoration: BoxDecoration(
                    color: c.accent,
                    shape: BoxShape.circle,
                  ),
                  child: Icon(
                    _player.playing
                        ? Icons.pause_rounded
                        : Icons.play_arrow_rounded,
                    size: 26,
                    color: c.brandFg,
                  ),
                ),
              ),
              _TransportControl(
                icon: Icons.keyboard_double_arrow_right_rounded,
                tooltip: tr('podcastNextLine'),
                onTap: () {
                  setState(() => _following = true);
                  _player.nextTurn();
                },
              ),
              _TransportControl(
                icon: Icons.skip_next_rounded,
                tooltip: tr('podcastNextEpisode'),
                onTap: () {
                  setState(() => _following = true);
                  _player.nextEpisode();
                },
              ),
            ],
          ),
        ),
      ],
    );

    final mini = Row(
      children: [
        GestureDetector(
          onTap: () {
            setState(() {
              _manualPinned = true;
              _following = true;
            });
            _player.toggle();
          },
          child: Container(
            width: 34,
            height: 34,
            alignment: Alignment.center,
            decoration: BoxDecoration(
              color: c.accent,
              shape: BoxShape.circle,
            ),
            child: Icon(
              _player.playing ? Icons.pause_rounded : Icons.play_arrow_rounded,
              size: 20,
              color: c.brandFg,
            ),
          ),
        ),
        const SizedBox(width: 10),
        Expanded(
          child: GestureDetector(
            behavior: HitTestBehavior.opaque,
            onTap: () => setState(() {
              _transportPinned = true;
              _transportVisible = true;
            }),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              mainAxisSize: MainAxisSize.min,
              children: [
                Text(
                  title,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(
                    fontSize: 12.5,
                    fontWeight: FontWeight.w700,
                    color: c.ink,
                  ),
                ),
                Text(
                  '$position$modeLabel$synthLabel',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(
                    fontSize: 10.5,
                    fontWeight: FontWeight.w600,
                    color: c.inkMuted,
                  ),
                ),
              ],
            ),
          ),
        ),
        GestureDetector(
          onTap: _cycleQuickSpeed,
          child: Container(
            constraints: const BoxConstraints(minWidth: 44),
            height: 28,
            alignment: Alignment.center,
            padding: const EdgeInsets.symmetric(horizontal: 8),
            decoration: BoxDecoration(
              borderRadius: BorderRadius.circular(14),
              border: Border.all(color: c.border),
            ),
            child: Text(
              formatPodcastSpeed(_player.rate),
              style: TextStyle(
                fontSize: 11,
                fontWeight: FontWeight.w700,
                color: c.inkMuted,
              ),
            ),
          ),
        ),
      ],
    );

    return GestureDetector(
      behavior: HitTestBehavior.opaque,
      onVerticalDragStart: _onTransportDragStart,
      onVerticalDragUpdate: _onTransportDragUpdate,
      onVerticalDragEnd: _onTransportDragEnd,
      onVerticalDragCancel: _onTransportDragCancel,
      child: Padding(
        padding: const EdgeInsets.fromLTRB(13, 0, 13, 8),
        child: Container(
          decoration: BoxDecoration(
            borderRadius: BorderRadius.circular(28),
            boxShadow: [
              BoxShadow(
                color: c.shadow.withOpacity(c.tabShadowOpacity * 0.8),
                blurRadius: 16,
                offset: const Offset(0, 8),
              ),
            ],
          ),
          child: Container(
            decoration: BoxDecoration(
              color: c.card,
              borderRadius: BorderRadius.circular(28),
              border: Border.all(color: c.cardBorder),
            ),
            padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 7),
            child: AnimatedSize(
              duration: const Duration(milliseconds: 260),
              curve: Curves.easeOutCubic,
              alignment: Alignment.bottomCenter,
              child: _transportVisible ? expanded : mini,
            ),
          ),
        ),
      ),
    );
  }
}

class _PodcastChatTurn extends StatelessWidget {
  const _PodcastChatTurn({
    required this.index,
    required this.role,
    required this.speaker,
    required this.content,
    required this.active,
    required this.highlight,
    required this.translation,
    required this.youLabel,
    required this.onTap,
  });

  final int index;
  final String role;
  final String speaker;
  final String content;
  final bool active;
  final ({int start, int length})? highlight;
  final String? translation;
  final String youLabel;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final mine = role == 'user';
    final range = highlight;
    final valid = range != null &&
        range.length > 0 &&
        range.start >= 0 &&
        range.start < content.length;
    final baseStyle = TextStyle(
      fontSize: 13,
      height: 1.45,
      fontWeight: FontWeight.w600,
      color: c.ink,
    );
    final textWidget = valid
        ? Text.rich(
            TextSpan(
              style: baseStyle,
              children: [
                TextSpan(text: content.substring(0, range.start)),
                TextSpan(
                  text: content.substring(
                    range.start,
                    math.min(range.start + range.length, content.length),
                  ),
                  style: TextStyle(
                    color: c.accentDeep,
                    fontWeight: FontWeight.w800,
                  ),
                ),
                TextSpan(
                  text: range.start + range.length < content.length
                      ? content.substring(range.start + range.length)
                      : '',
                ),
              ],
            ),
          )
        : Text(content, style: baseStyle);

    final bubble = Container(
      constraints: BoxConstraints(
        maxWidth: MediaQuery.of(context).size.width * (mine ? 0.78 : 0.82),
      ),
      padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 10),
      decoration: BoxDecoration(
        color: active ? Color.alphaBlend(c.accentSoft, c.card) : c.card,
        borderRadius: BorderRadius.only(
          topLeft: const Radius.circular(20),
          topRight: const Radius.circular(20),
          bottomLeft: Radius.circular(mine ? 20 : 7),
          bottomRight: Radius.circular(mine ? 7 : 20),
        ),
        border: Border.all(
          color: active ? c.accent : c.cardBorder,
          width: active ? 1.2 : 1,
        ),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        mainAxisSize: MainAxisSize.min,
        children: [
          Text(
            mine ? youLabel : speaker,
            style: TextStyle(
              fontSize: 10,
              fontWeight: FontWeight.w800,
              color: active ? c.accentDeep : c.inkMuted,
            ),
          ),
          const SizedBox(height: 2),
          textWidget,
          if (translation != null && translation!.isNotEmpty)
            Padding(
              padding: const EdgeInsets.only(top: 2),
              child: Text(
                translation!,
                style: TextStyle(
                  fontSize: 11.5,
                  height: 1.45,
                  color: c.inkMuted,
                ),
              ),
            ),
        ],
      ),
    );

    return Padding(
      padding: const EdgeInsets.only(bottom: 8),
      child: GestureDetector(
        onTap: onTap,
        behavior: HitTestBehavior.opaque,
        child: Row(
          mainAxisAlignment:
              mine ? MainAxisAlignment.end : MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.end,
          children: [
            if (!mine) ...[
              const FoxAvatar(size: 30, showHeadset: true),
              const SizedBox(width: 7),
            ],
            Flexible(child: bubble),
            if (mine) ...[
              const SizedBox(width: 7),
              const LearnerAvatar(size: 30),
            ],
          ],
        ),
      ),
    );
  }
}

class _TransportControl extends StatelessWidget {
  const _TransportControl({
    required this.icon,
    required this.tooltip,
    required this.onTap,
  });

  final IconData icon;
  final String tooltip;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    return Tooltip(
      message: tooltip,
      child: Semantics(
        button: true,
        label: tooltip,
        child: GestureDetector(
          onTap: onTap,
          child: Container(
            width: 34,
            height: 34,
            alignment: Alignment.center,
            decoration: BoxDecoration(
              color: c.card,
              shape: BoxShape.circle,
              border: Border.all(color: c.border),
            ),
            child: Icon(icon, size: 19, color: c.ink),
          ),
        ),
      ),
    );
  }
}

class _StudioAction extends StatelessWidget {
  const _StudioAction({required this.label, required this.onTap});

  final String label;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    return GestureDetector(
      onTap: onTap,
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 5),
        decoration: BoxDecoration(
          color: c.card,
          borderRadius: BorderRadius.circular(999),
          border: Border.all(color: c.cardBorder),
        ),
        child: Text(
          label,
          style: TextStyle(
            fontSize: 11.5,
            fontWeight: FontWeight.w800,
            color: c.ink,
          ),
        ),
      ),
    );
  }
}

class _LiveDot extends StatefulWidget {
  const _LiveDot({required this.on});

  final bool on;

  @override
  State<_LiveDot> createState() => _LiveDotState();
}

class _LiveDotState extends State<_LiveDot>
    with SingleTickerProviderStateMixin {
  late final AnimationController _controller = AnimationController(
    vsync: this,
    duration: const Duration(milliseconds: 700),
    lowerBound: 0.25,
    upperBound: 1,
    value: 1,
  );

  @override
  void initState() {
    super.initState();
    if (widget.on) _controller.repeat(reverse: true);
  }

  @override
  void didUpdateWidget(covariant _LiveDot oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (widget.on != oldWidget.on) {
      if (widget.on) {
        _controller.repeat(reverse: true);
      } else {
        _controller
          ..stop()
          ..value = 1;
      }
    }
  }

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    return FadeTransition(
      opacity: _controller,
      child: Container(
        width: 6,
        height: 6,
        decoration: BoxDecoration(
          color: widget.on ? c.accent : c.inkMuted,
          shape: BoxShape.circle,
        ),
      ),
    );
  }
}

class _PodcastSettingsLauncher extends StatefulWidget {
  const _PodcastSettingsLauncher({
    required this.player,
    required this.translationEnabled,
    required this.onTranslationChanged,
    required this.onGenerateEpisode,
    required this.onAutoplayOff,
    required this.onRateChange,
    required this.onAutoplayChanged,
    required this.onPauseEachLineChanged,
    required this.onLoopLineChanged,
  });

  final RehearsePodcastPlayer player;
  final bool translationEnabled;
  final ValueChanged<bool> onTranslationChanged;
  final Future<void> Function() onGenerateEpisode;
  final VoidCallback onAutoplayOff;
  final void Function(double rate, bool restart) onRateChange;
  final ValueChanged<bool> onAutoplayChanged;
  final ValueChanged<bool> onPauseEachLineChanged;
  final ValueChanged<bool> onLoopLineChanged;

  @override
  State<_PodcastSettingsLauncher> createState() =>
      _PodcastSettingsLauncherState();
}

class _PodcastSettingsLauncherState extends State<_PodcastSettingsLauncher> {
  bool _generating = false;

  @override
  Widget build(BuildContext context) {
    return AnimatedBuilder(
      animation: widget.player,
      builder: (context, _) {
        final player = widget.player;
        return RehearsePodcastSettingsSheet(
          rate: player.rate,
          onRate: (rate) => widget.onRateChange(rate, false),
          autoplay: player.autoplay,
          onAutoplay: (value) {
            player.setAutoplay(value);
            widget.onAutoplayChanged(value);
            if (!value) widget.onAutoplayOff();
          },
          pauseEachLine: player.pauseEachLine,
          onPauseEachLine: (value) {
            player.setPauseEachLine(value);
            widget.onPauseEachLineChanged(value);
          },
          loopLine: player.loopLine,
          onLoopLine: (value) {
            player.setLoopLine(value);
            widget.onLoopLineChanged(value);
          },
          translation: widget.translationEnabled,
          onTranslation: widget.onTranslationChanged,
          generating: _generating,
          onGenerate: () async {
            if (_generating) return;
            setState(() => _generating = true);
            await widget.onGenerateEpisode();
            if (mounted) setState(() => _generating = false);
          },
          onClose: () => Navigator.of(context).maybePop(),
        );
      },
    );
  }
}
