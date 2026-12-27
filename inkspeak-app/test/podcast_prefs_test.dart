import 'package:flutter_test/flutter_test.dart';
import 'package:inkspeak_app/core/podcast_prefs.dart';
import 'package:inkspeak_app/core/rehearse_podcast.dart';

void main() {
  group('PodcastPrefs', () {
    test('defaults and storage round-trip', () {
      const defaults = PodcastPrefs();
      expect(defaults.rate, 1.0);
      expect(defaults.autoplay, isTrue);
      expect(defaults.pauseEachLine, isFalse);
      expect(defaults.loopLine, isFalse);
      expect(defaults.translationEnabled, isTrue);

      final parsed = PodcastPrefs.fromStorage(const {
        PodcastPrefsStore.rateKey: '1.25',
        PodcastPrefsStore.autoplayKey: '0',
        PodcastPrefsStore.pauseEachLineKey: '1',
        PodcastPrefsStore.loopLineKey: '0',
        PodcastPrefsStore.translationKey: '0',
      });
      expect(parsed.rate, 1.25);
      expect(parsed.autoplay, isFalse);
      expect(parsed.pauseEachLine, isTrue);
      expect(parsed.loopLine, isFalse);
      expect(parsed.translationEnabled, isFalse);

      final stored = parsed.toStorage();
      expect(stored[PodcastPrefsStore.rateKey], '1.25');
      expect(stored[PodcastPrefsStore.autoplayKey], '0');
      expect(stored[PodcastPrefsStore.pauseEachLineKey], '1');
      expect(stored[PodcastPrefsStore.loopLineKey], '0');
      expect(stored[PodcastPrefsStore.translationKey], '0');
    });

    test('invalid storage values fall back to defaults', () {
      final parsed = PodcastPrefs.fromStorage(const {
        PodcastPrefsStore.rateKey: '9',
        PodcastPrefsStore.autoplayKey: 'yes',
        PodcastPrefsStore.pauseEachLineKey: null,
        PodcastPrefsStore.loopLineKey: 'nope',
        PodcastPrefsStore.translationKey: '',
      });
      expect(parsed.rate, 1.0);
      expect(parsed.autoplay, isTrue);
      expect(parsed.pauseEachLine, isFalse);
      expect(parsed.loopLine, isFalse);
      expect(parsed.translationEnabled, isTrue);
    });

    test('rate clamping and mutual exclusions', () {
      const base = PodcastPrefs();
      expect(base.withRate(5).rate, 2.0);
      expect(base.withRate(0.1).rate, 0.5);
      expect(base.withRate(1.25).rate, 1.25);

      final paused = base.withAutoplay(true).withPauseEachLine(true);
      expect(paused.pauseEachLine, isTrue);
      expect(paused.autoplay, isFalse);
      expect(paused.loopLine, isFalse);

      // Enabling loop disables pause-each-line and autoplay.
      final looped = paused.withLoopLine(true);
      expect(looped.loopLine, isTrue);
      expect(looped.pauseEachLine, isFalse);
      expect(looped.autoplay, isFalse);

      // Disabling keeps the other flags untouched.
      final disabled = looped.withLoopLine(false);
      expect(disabled.loopLine, isFalse);
      expect(disabled.pauseEachLine, isFalse);
      expect(disabled.autoplay, isFalse);

      expect(base.withTranslationEnabled(false).translationEnabled, isFalse);
    });
  });

  group('applyPodcastPrefsToPlayer', () {
    RehearsePodcastPlayer newPlayer() => RehearsePodcastPlayer(
          episodes: buildRehearsePodcastEpisodes('第一册'),
          onSpeak: (text, rate, role) async {},
          onStop: () async {},
        );

    test('restores rate, autoplay, pause-each-line and loop-line', () {
      final player = newPlayer();
      applyPodcastPrefsToPlayer(
        player,
        const PodcastPrefs(
          rate: 1.5,
          autoplay: false,
          pauseEachLine: true,
        ),
      );
      expect(player.rate, 1.5);
      expect(player.autoplay, isFalse);
      expect(player.pauseEachLine, isTrue);
      expect(player.loopLine, isFalse);

      final looped = newPlayer();
      applyPodcastPrefsToPlayer(
        looped,
        const PodcastPrefs(autoplay: true, loopLine: true),
      );
      expect(looped.loopLine, isTrue);
      expect(looped.pauseEachLine, isFalse);
      expect(looped.autoplay, isFalse);
    });

    test('plain autoplay-off is preserved when neither loop mode is on', () {
      final player = newPlayer();
      applyPodcastPrefsToPlayer(player, const PodcastPrefs(autoplay: false));
      expect(player.autoplay, isFalse);
      expect(player.pauseEachLine, isFalse);
      expect(player.loopLine, isFalse);
    });
  });
}
