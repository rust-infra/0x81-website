import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:just_audio/just_audio.dart';

import 'models.dart';
import 'podcast_storage.dart';

class PodcastPlayerController extends ChangeNotifier {
  PodcastPlayerController._() {
    _positionSub = _player.positionStream.listen((position) {
      final ms = position.inMilliseconds;
      if ((ms - _currentMs).abs() >= 250 || ms == 0) {
        _currentMs = ms;
        notifyListeners();
      }
    });
    _durationSub = _player.durationStream.listen((duration) {
      final ms = duration?.inMilliseconds ?? 0;
      if (ms != _durationMs) {
        _durationMs = ms;
        notifyListeners();
      }
    });
    _stateSub = _player.playerStateStream.listen((state) {
      final playing = state.playing;
      if (playing != _playing) {
        _playing = playing;
        notifyListeners();
      }
      if (state.processingState == ProcessingState.completed) {
        if (_videoId.isNotEmpty) {
          unawaited(PodcastStorage.clearProgress(_videoId));
        }
        _playing = false;
        notifyListeners();
      }
    });
  }

  static final PodcastPlayerController instance = PodcastPlayerController._();

  final AudioPlayer _player = AudioPlayer();
  StreamSubscription<Duration>? _positionSub;
  StreamSubscription<Duration?>? _durationSub;
  StreamSubscription<PlayerState>? _stateSub;
  Timer? _saveTimer;

  String _videoId = '';
  String _title = '';
  String _channel = '';
  String _youtubeUrl = '';
  String _sourceUrl = '';
  List<TimedCaption> _captions = const [];
  List<String> _translations = const [];
  bool _playing = false;
  int _currentMs = 0;
  int _durationMs = 0;
  double _speed = 1.0;

  bool get hasSource => _videoId.isNotEmpty && _sourceUrl.isNotEmpty;
  String get videoId => _videoId;
  String get title => _title;
  String get channel => _channel;
  String get youtubeUrl => _youtubeUrl;
  bool get playing => _playing;
  int get currentMs => _currentMs;
  int get durationMs => _durationMs;
  double get speed => _speed;
  List<TimedCaption> get captions => _captions;
  List<String> get translations => _translations;

  int get activeCaptionIndex {
    if (_captions.isEmpty || _currentMs <= 0) return -1;
    for (var i = 0; i < _captions.length; i++) {
      final caption = _captions[i];
      if (_currentMs >= caption.startMs && _currentMs < caption.endMs) return i;
    }
    return -1;
  }

  TimedCaption? get activeCaption {
    final index = activeCaptionIndex;
    if (index < 0) return null;
    return _captions[index];
  }

  void setTranslations(List<String> translations) {
    _translations = translations;
    notifyListeners();
  }

  Future<int> ensure({
    required String videoId,
    required String url,
    required String youtubeUrl,
    required String title,
    required String channel,
    required List<TimedCaption> captions,
  }) async {
    if (_sourceUrl == url && _videoId == videoId) {
      _title = title;
      _channel = channel;
      _captions = captions;
      notifyListeners();
      return 0;
    }
    await _teardown();
    _videoId = videoId;
    _sourceUrl = url;
    _youtubeUrl = youtubeUrl;
    _title = title;
    _channel = channel;
    _captions = captions;
    _translations = const [];
    _playing = false;
    _currentMs = 0;
    _durationMs = 0;
    _speed = 1.0;
    notifyListeners();

    try {
      await _player.setAudioSource(AudioSource.uri(Uri.parse(url)));
      final saved = await PodcastStorage.loadProgress(videoId);
      final startMs = _pickResume(saved);
      if (startMs > 0) {
        await _player.seek(Duration(milliseconds: startMs));
        _currentMs = startMs;
      }
      _durationMs = _player.duration?.inMilliseconds ?? 0;
      unawaited(_player.play().catchError((_) {}));
      _startSaveTimer();
      notifyListeners();
      return startMs;
    } catch (error) {
      rethrow;
    }
  }

  void togglePlay() {
    if (!hasSource) return;
    if (_playing) {
      unawaited(_player.pause());
      unawaited(flushProgress());
    } else {
      unawaited(_player.play().catchError((_) {}));
    }
  }

  void seekTo(int ms) {
    final target = ms < 0 ? 0 : ms;
    _currentMs = target;
    unawaited(_player.seek(Duration(milliseconds: target)));
    notifyListeners();
  }

  void setSpeed(double speed) {
    _speed = speed;
    unawaited(_player.setSpeed(speed));
    notifyListeners();
  }

  Future<void> flushProgress() => _saveProgress();

  int _pickResume(PodcastProgress? saved) {
    if (saved == null) return 0;
    final position = saved.positionMs;
    if (position < 5000) return 0;
    if (saved.durationMs > 0 && position > saved.durationMs - 10000) return 0;
    return position;
  }

  void _startSaveTimer() {
    _saveTimer?.cancel();
    _saveTimer = Timer.periodic(const Duration(seconds: 5), (_) {
      if (_playing && _currentMs > 0) unawaited(_saveProgress());
    });
  }

  Future<void> _saveProgress() async {
    if (_videoId.isEmpty || _currentMs <= 0 || !hasSource) return;
    await PodcastStorage.saveProgress(
      _videoId,
      PodcastProgress(
        at: DateTime.now().millisecondsSinceEpoch,
        positionMs: _currentMs,
        durationMs: _durationMs,
      ),
    );
  }

  Future<void> _teardown() async {
    _saveTimer?.cancel();
    _saveTimer = null;
    await _saveProgress();
    try {
      await _player.stop();
    } catch (_) {}
    _sourceUrl = '';
    _playing = false;
    _currentMs = 0;
    _durationMs = 0;
  }

  @override
  void dispose() {
    _saveTimer?.cancel();
    unawaited(_positionSub?.cancel());
    unawaited(_durationSub?.cancel());
    unawaited(_stateSub?.cancel());
    unawaited(_player.dispose());
    super.dispose();
  }
}
