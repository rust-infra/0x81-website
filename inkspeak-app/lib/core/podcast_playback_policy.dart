import 'dart:async';
import 'dart:math' as math;

import 'models.dart';
import 'rehearse_podcast.dart';

/// Transport visibility policy, mirrored from
/// `rehearse-app/src/lib/podcast-transport.ts`.
enum PodcastTransportVisibility { show, hide, keep }

PodcastTransportVisibility nextPodcastTransportVisibility({
  required bool playing,
  required bool autoplay,
  required bool manualPinned,
  required bool userPinned,
  required bool started,
}) {
  if (userPinned) return PodcastTransportVisibility.keep;
  if (playing) {
    return autoplay && !manualPinned
        ? PodcastTransportVisibility.hide
        : PodcastTransportVisibility.show;
  }
  return started
      ? PodcastTransportVisibility.show
      : PodcastTransportVisibility.keep;
}

class PodcastClipSource {
  const PodcastClipSource({required this.uri, required this.headers});

  final String uri;
  final Map<String, String> headers;
}

/// Resolves a ready clip into a Bearer-authenticated media source, matching
/// `resolvePodcastClipSource` in `rehearse-app/src/lib/podcast-video.ts`.
PodcastClipSource? resolvePodcastClipSource(
  PodcastClipStatus status,
  String? token,
  String baseUrl,
) {
  final trimmedToken = token?.trim() ?? '';
  final url = status.url ?? '';
  if (status.status != 'ready' || url.isEmpty || trimmedToken.isEmpty) {
    return null;
  }
  final base = baseUrl.replaceFirst(RegExp(r'/+$'), '');
  final uri = url.startsWith('http://') || url.startsWith('https://')
      ? url
      : '$base$url';
  return PodcastClipSource(
    uri: uri,
    headers: {'Authorization': 'Bearer $trimmedToken'},
  );
}

/// Backoff schedule for polling a queued/processing clip before falling back
/// to TTS (~6.6s total).
const kPodcastClipPollDelaysMs = <int>[300, 500, 800, 1200, 1600, 2200];

/// Polls clip status while it is `queued`/`processing`; stops on `ready`,
/// terminal states (`failed`/`missing`) or when delays are exhausted.
Future<PodcastClipStatus> waitForPodcastClip({
  required PodcastClipStatus initial,
  required Future<PodcastClipStatus> Function(String clipKey) status,
  List<int> delaysMs = kPodcastClipPollDelaysMs,
  Future<void> Function(int ms)? wait,
}) async {
  var clipState = initial;
  final pause =
      wait ?? (int ms) => Future<void>.delayed(Duration(milliseconds: ms));
  for (var i = 0; i < delaysMs.length; i++) {
    final state = clipState.status;
    if (state != 'queued' && state != 'processing') break;
    final clipKey = clipState.key;
    if (clipKey.isEmpty) break;
    await pause(delaysMs[i]);
    try {
      clipState = await status(clipKey);
    } catch (_) {
      break;
    }
  }
  return clipState;
}

class PodcastNowPlayingMetadata {
  const PodcastNowPlayingMetadata({
    required this.title,
    required this.artist,
    required this.albumTitle,
    this.artworkUrl,
    this.elapsedSec,
    this.durationSec,
  });

  final String title;
  final String artist;
  final String albumTitle;
  final String? artworkUrl;
  final double? elapsedSec;
  final double? durationSec;

  Map<String, dynamic> toMap() => {
        'title': title,
        'artist': artist,
        'albumTitle': albumTitle,
        if (artworkUrl != null && artworkUrl!.isNotEmpty)
          'artworkUrl': artworkUrl,
        if (elapsedSec != null) 'elapsedTime': elapsedSec,
        if (durationSec != null) 'duration': durationSec,
      };
}

/// Mirrors the screen's TTS word-timer estimate:
/// `((max(2.5, words / 2.5) + 0.45) / rate)` seconds.
double estimatePodcastTurnSeconds(String text, double rate) {
  final words =
      text.trim().split(RegExp(r'\s+')).where((word) => word.isNotEmpty).length;
  final safeRate = rate < 0.5 ? 0.5 : rate;
  return (math.max(2.5, words / 2.5) + 0.45) / safeRate;
}

({double elapsed, double duration}) podcastEpisodeProgress(
  RehearsePodcastEpisode episode,
  int turnIndex,
  double rate,
) {
  var elapsed = 0.0;
  var duration = 0.0;
  for (var i = 0; i < episode.turns.length; i++) {
    final seconds = estimatePodcastTurnSeconds(episode.turns[i].content, rate);
    duration += seconds;
    if (i < turnIndex) elapsed += seconds;
  }
  if (elapsed > duration) elapsed = duration;
  return (elapsed: elapsed, duration: duration);
}

/// Mirrors `podcastNowPlayingMetadata` in `rehearse-app/src/lib/podcast.ts`.
PodcastNowPlayingMetadata podcastNowPlayingMetadata(
  RehearsePodcastEpisode episode, {
  String? hostName,
  int? turnIndex,
  double rate = 1.0,
  String? artworkUrl,
}) {
  final parts = splitPodcastEpisodeTitle(episode.title);
  final host = (hostName ?? '').trim().isEmpty ? 'Echo' : hostName!.trim();
  final artist =
      episode.coachName.isEmpty ? host : '$host · ${episode.coachName}';
  final albumTitle = 'Lesson ${episode.lessonNumber} · ${episode.lessonTitle}';
  double? elapsedSec;
  double? durationSec;
  if (turnIndex != null) {
    final progress = podcastEpisodeProgress(episode, turnIndex, rate);
    elapsedSec = progress.elapsed;
    durationSec = progress.duration;
  }
  return PodcastNowPlayingMetadata(
    title: parts.title.isEmpty ? episode.title : parts.title,
    artist: artist,
    albumTitle: albumTitle,
    artworkUrl: artworkUrl,
    elapsedSec: elapsedSec,
    durationSec: durationSec,
  );
}
