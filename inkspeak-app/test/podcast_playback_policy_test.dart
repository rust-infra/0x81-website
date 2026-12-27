import 'package:flutter_test/flutter_test.dart';
import 'package:inkspeak_app/core/models.dart';
import 'package:inkspeak_app/core/podcast_playback_policy.dart';
import 'package:inkspeak_app/core/rehearse_podcast.dart';

void main() {
  group('nextPodcastTransportVisibility', () {
    test('user pin keeps the current state', () {
      expect(
        nextPodcastTransportVisibility(
          playing: true,
          autoplay: true,
          manualPinned: false,
          userPinned: true,
          started: true,
        ),
        PodcastTransportVisibility.keep,
      );
    });

    test('autoplay while playing hides the transport', () {
      expect(
        nextPodcastTransportVisibility(
          playing: true,
          autoplay: true,
          manualPinned: false,
          userPinned: false,
          started: true,
        ),
        PodcastTransportVisibility.hide,
      );
    });

    test('manual pin or autoplay-off shows the transport while playing', () {
      expect(
        nextPodcastTransportVisibility(
          playing: true,
          autoplay: true,
          manualPinned: true,
          userPinned: false,
          started: true,
        ),
        PodcastTransportVisibility.show,
      );
      expect(
        nextPodcastTransportVisibility(
          playing: true,
          autoplay: false,
          manualPinned: false,
          userPinned: false,
          started: true,
        ),
        PodcastTransportVisibility.show,
      );
    });

    test('paused shows only after playback started', () {
      expect(
        nextPodcastTransportVisibility(
          playing: false,
          autoplay: true,
          manualPinned: false,
          userPinned: false,
          started: true,
        ),
        PodcastTransportVisibility.show,
      );
      expect(
        nextPodcastTransportVisibility(
          playing: false,
          autoplay: true,
          manualPinned: false,
          userPinned: false,
          started: false,
        ),
        PodcastTransportVisibility.keep,
      );
    });
  });

  group('resolvePodcastClipSource', () {
    const ready = PodcastClipStatus(
      key: 'abc',
      status: 'ready',
      url: '/api/rehearse/podcast/clips/abc/video',
    );

    test('resolves relative URLs against the rehearse base with auth', () {
      final source = resolvePodcastClipSource(
        ready,
        'token-123',
        'http://localhost:4324/',
      );
      expect(source, isNotNull);
      expect(source!.uri,
          'http://localhost:4324/api/rehearse/podcast/clips/abc/video');
      expect(source.headers['Authorization'], 'Bearer token-123');
    });

    test('keeps absolute URLs intact', () {
      final source = resolvePodcastClipSource(
        const PodcastClipStatus(
          key: 'abc',
          status: 'ready',
          url: 'https://cdn.example.com/clip.mp4',
        ),
        't',
        'http://localhost:4324',
      );
      expect(source!.uri, 'https://cdn.example.com/clip.mp4');
    });

    test('returns null unless ready, url and token are present', () {
      expect(resolvePodcastClipSource(ready, null, 'http://x'), isNull);
      expect(resolvePodcastClipSource(ready, '   ', 'http://x'), isNull);
      expect(
        resolvePodcastClipSource(
          const PodcastClipStatus(key: 'abc', status: 'queued'),
          't',
          'http://x',
        ),
        isNull,
      );
      expect(
        resolvePodcastClipSource(
          const PodcastClipStatus(key: 'abc', status: 'failed', url: '/v.mp4'),
          't',
          'http://x',
        ),
        isNull,
      );
    });
  });

  group('waitForPodcastClip', () {
    test('polls queued/processing with backoff until ready', () async {
      final delays = <int>[];
      final keys = <String>[];
      final result = await waitForPodcastClip(
        initial: const PodcastClipStatus(key: 'k1', status: 'queued'),
        delaysMs: const [300, 500, 800],
        wait: (ms) async => delays.add(ms),
        status: (clipKey) async {
          keys.add(clipKey);
          return keys.length == 1
              ? const PodcastClipStatus(key: 'k1', status: 'processing')
              : const PodcastClipStatus(
                  key: 'k1',
                  status: 'ready',
                  url: '/v.mp4',
                );
        },
      );
      expect(result.status, 'ready');
      expect(keys, ['k1', 'k1']);
      expect(delays, [300, 500]);
    });

    test('stops immediately on ready initial state', () async {
      var calls = 0;
      final result = await waitForPodcastClip(
        initial: const PodcastClipStatus(
          key: 'k1',
          status: 'ready',
          url: '/v.mp4',
        ),
        wait: (_) async => fail('should not wait'),
        status: (_) async {
          calls += 1;
          return const PodcastClipStatus(key: 'k1', status: 'ready');
        },
      );
      expect(result.status, 'ready');
      expect(calls, 0);
    });

    test('stops on failed and on poll errors', () async {
      final failed = await waitForPodcastClip(
        initial: const PodcastClipStatus(key: 'k1', status: 'processing'),
        delaysMs: const [10, 20, 30],
        wait: (_) async {},
        status: (_) async =>
            const PodcastClipStatus(key: 'k1', status: 'failed'),
      );
      expect(failed.status, 'failed');

      var attempts = 0;
      final errored = await waitForPodcastClip(
        initial: const PodcastClipStatus(key: 'k1', status: 'queued'),
        delaysMs: const [10, 20, 30],
        wait: (_) async {},
        status: (_) async {
          attempts += 1;
          throw StateError('network down');
        },
      );
      expect(errored.status, 'queued');
      expect(attempts, 1);
    });

    test('exhausting the schedule returns the last known state', () async {
      final delays = <int>[];
      final result = await waitForPodcastClip(
        initial: const PodcastClipStatus(key: 'k1', status: 'queued'),
        delaysMs: const [100, 200],
        wait: (ms) async => delays.add(ms),
        status: (_) async =>
            const PodcastClipStatus(key: 'k1', status: 'processing'),
      );
      expect(result.status, 'processing');
      expect(delays, [100, 200]);
    });
  });

  group('podcastNowPlayingMetadata', () {
    const episode = RehearsePodcastEpisode(
      id: 'e1',
      title: 'Dialogue 1: New Colleague Introduction(新同事入职介绍)',
      lessonTitle: 'First Day',
      lessonNumber: 3,
      deck: '第一册',
      track: 'main',
      coachName: 'Emma',
      turns: [
        RehearsePodcastTurn(role: 'coach', content: 'Hello there.'),
        RehearsePodcastTurn(
          role: 'user',
          content: 'This is a longer sentence for the second turn.',
        ),
      ],
    );

    test('strips the Chinese subtitle and includes course info', () {
      final metadata = podcastNowPlayingMetadata(episode);
      expect(metadata.title, 'Dialogue 1: New Colleague Introduction');
      expect(metadata.artist, 'Echo · Emma');
      expect(metadata.albumTitle, 'Lesson 3 · First Day');
      expect(metadata.elapsedSec, isNull);
      expect(metadata.durationSec, isNull);
    });

    test('includes artwork, localized host and per-episode progress', () {
      final metadata = podcastNowPlayingMetadata(
        episode,
        hostName: '小演',
        artworkUrl: 'file:///cover.png',
        turnIndex: 1,
        rate: 1.5,
      );
      expect(metadata.artist, '小演 · Emma');
      expect(metadata.artworkUrl, 'file:///cover.png');
      final progress = podcastEpisodeProgress(episode, 1, 1.5);
      expect(metadata.elapsedSec, progress.elapsed);
      expect(metadata.durationSec, progress.duration);
      expect(metadata.elapsedSec! > 0, isTrue);
      expect(metadata.durationSec! > metadata.elapsedSec!, isTrue);
      final map = metadata.toMap();
      expect(map['title'], 'Dialogue 1: New Colleague Introduction');
      expect(map['artist'], '小演 · Emma');
      expect(map['artworkUrl'], 'file:///cover.png');
      expect(map['elapsedTime'], progress.elapsed);
      expect(map['duration'], progress.duration);
    });
  });
}
