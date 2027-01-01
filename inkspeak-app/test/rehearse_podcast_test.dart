import 'package:flutter_test/flutter_test.dart';
import 'package:inkspeak_app/core/models.dart';
import 'package:inkspeak_app/core/rehearse_podcast.dart';

const _backendHashVector = [
  'Hello.',
  'Nice to meet you.',
];

/// Same as the backend `coach.SourceHash` / JS alignment vector:
/// trimmed lines each followed by a NUL byte, SHA-256 lowercase hex.
const _expectedSourceHash =
    '8138c9763e3914afaf5078ba5154c07416922a3f6a59f03c08672c00149cd096';

void main() {
  group('buildRehearsePodcastEpisodes', () {
    test('builds 第一册 with stable ids, lessons and turn counts', () {
      final episodes = buildRehearsePodcastEpisodes('第一册');
      expect(episodes, isNotEmpty);
      expect(episodes.every((e) => e.turns.isNotEmpty), isTrue);
      expect(episodes.every((e) => e.deck == '第一册'), isTrue);
      final ids = episodes.map((e) => e.id).toList();
      expect(ids.toSet().length, ids.length);
      expect(
          buildRehearsePodcastEpisodes('第一册').map((e) => e.id).toList(), ids);
      final first = episodes.first;
      expect(first.lessonNumber, greaterThanOrEqualTo(1));
      expect(first.lessonTitle, isNotEmpty);
      expect(first.coachName, isNotEmpty);
      expect(first.track, isNotEmpty);
      expect(first.minutes, greaterThanOrEqualTo(1));
    });

    test('builds 第二册 separately and rejects unknown decks', () {
      final deck1 = buildRehearsePodcastEpisodes('第一册');
      final deck2 = buildRehearsePodcastEpisodes('第二册');
      expect(deck2, isNotEmpty);
      expect(deck2.every((e) => e.deck == '第二册'), isTrue);
      expect(
        deck1.map((e) => e.id).toSet().intersection(
              deck2.map((e) => e.id).toSet(),
            ),
        isEmpty,
      );
      expect(buildRehearsePodcastEpisodes('不存在'), isEmpty);
    });
  });

  group('splitPodcastEpisodeTitle', () {
    test('splits Chinese subtitle from the English title', () {
      final parts = splitPodcastEpisodeTitle(
        'Dialogue 1: New Colleague Introduction(新同事入职介绍)',
      );
      expect(parts.title, 'Dialogue 1: New Colleague Introduction');
      expect(parts.subtitle, '新同事入职介绍');
    });

    test('supports full-width parentheses and keeps plain titles', () {
      expect(
        splitPodcastEpisodeTitle('Dialogue 2: Interview（面试）'),
        (title: 'Dialogue 2: Interview', subtitle: '面试'),
      );
      expect(
        splitPodcastEpisodeTitle('Dialogue 3: Plain'),
        (title: 'Dialogue 3: Plain', subtitle: null),
      );
    });
  });

  group('podcastSourceHash', () {
    test('matches the fixed backend alignment vector', () {
      expect(podcastSourceHash(_backendHashVector), _expectedSourceHash);
    });

    test('trims lines and terminates each with NUL', () {
      expect(
        podcastSourceHash(['  Hello.  ', 'Nice to meet you.']),
        _expectedSourceHash,
      );
      expect(podcastSourceHash(['Hello.']), isNot(_expectedSourceHash));
    });
  });

  group('translations', () {
    const episode = RehearsePodcastEpisode(
      id: 'ep-1',
      title: 'Dialogue 1: Test',
      lessonTitle: 'Lesson',
      lessonNumber: 1,
      deck: '第一册',
      track: 'main',
      coachName: 'Echo',
      turns: [
        RehearsePodcastTurn(role: 'coach', content: 'Hello.'),
        RehearsePodcastTurn(role: 'user', content: 'Hi there.'),
        RehearsePodcastTurn(role: 'coach', content: 'How are you?'),
      ],
    );

    test('episodeTranslationTurns mirrors the episode turns', () {
      final turns = episodeTranslationTurns(episode);
      expect(turns.length, 3);
      expect(turns[0].speaker, 'coach');
      expect(turns[1].text, 'Hi there.');
    });

    test('episodeSourceLines and episodeSpeakers map turns', () {
      expect(
          episodeSourceLines(episode), ['Hello.', 'Hi there.', 'How are you?']);
      expect(episodeSpeakers(episode), ['coach', 'user', 'coach']);
    });

    test('indexPodcastTranslations places items by turn and ignores invalid',
        () {
      final indexed = indexPodcastTranslations(
        const [
          PodcastTranslationItem(
            turnIndex: 2,
            speaker: 'coach',
            sourceText: 'How are you?',
            translation: '你好吗？',
          ),
          PodcastTranslationItem(
            turnIndex: -1,
            speaker: 'coach',
            sourceText: 'x',
            translation: '无效',
          ),
          PodcastTranslationItem(
            turnIndex: 9,
            speaker: 'user',
            sourceText: 'y',
            translation: '越界',
          ),
          PodcastTranslationItem(
            turnIndex: 0,
            speaker: 'coach',
            sourceText: 'Hello.',
            translation: '',
          ),
        ],
        3,
      );
      expect(indexed, ['', '', '你好吗？']);
    });

    test('bundledEpisodeTranslations uses the bundled map and empty gaps', () {
      final episodes = buildRehearsePodcastEpisodes('第一册');
      final first = episodes.first;
      final bundled = bundledEpisodeTranslations(first.id, first.turns.length);
      expect(bundled.length, first.turns.length);
      expect(bundled.any((t) => t.isNotEmpty), isTrue);
      final missing = bundledEpisodeTranslations('missing-id', 2);
      expect(missing, ['', '']);
    });
  });

  group('estimateWordRange', () {
    test('returns null for blank text', () {
      expect(estimateWordRange('   ', 0.5), isNull);
    });

    test('tracks proportional word position', () {
      const text = 'aa bbbb cc';
      expect(estimateWordRange(text, 0), (start: 0, length: 2));
      expect(estimateWordRange(text, 0.4), (start: 3, length: 4));
      expect(estimateWordRange(text, 1), (start: 8, length: 2));
      expect(estimateWordRange(text, 2), (start: 8, length: 2));
    });
  });

  group('RehearsePodcastPlayer', () {
    RehearsePodcastEpisode ep(String id, List<String> lines) =>
        RehearsePodcastEpisode(
          id: id,
          title: id,
          lessonTitle: 'Lesson',
          lessonNumber: 1,
          deck: '第一册',
          track: 'main',
          coachName: 'Echo',
          turns: [
            for (var i = 0; i < lines.length; i++)
              RehearsePodcastTurn(
                role: i.isEven ? 'coach' : 'user',
                content: lines[i],
              ),
          ],
        );

    test('autoplay advances turns and episodes then finishes', () async {
      final spoken = <String>[];
      final player = RehearsePodcastPlayer(
        episodes: [
          ep('e1', ['A', 'B']),
          ep('e2', ['C'])
        ],
        onSpeak: (text, rate, role) async => spoken.add(text),
        onStop: () async {},
      );
      player.play();
      await Future<void>.delayed(const Duration(milliseconds: 1400));
      expect(spoken, ['A', 'B', 'C']);
      expect(player.playing, isFalse);
      expect(player.finished, isTrue);
      expect(player.episodeIndex, 1);
      player.dispose();
    });

    test('autoplay off stops at the end of the current episode', () async {
      final spoken = <String>[];
      final player = RehearsePodcastPlayer(
        episodes: [
          ep('e1', ['A']),
          ep('e2', ['B'])
        ],
        onSpeak: (text, rate, role) async => spoken.add(text),
        onStop: () async {},
        initialAutoplay: false,
      );
      player.play();
      await Future<void>.delayed(const Duration(milliseconds: 700));
      expect(spoken, ['A']);
      expect(player.playing, isFalse);
      expect(player.finished, isTrue);
      expect(player.episodeIndex, 0);
      player.dispose();
    });

    test('pauseEachLine stops before the next turn', () async {
      final spoken = <String>[];
      final player = RehearsePodcastPlayer(
        episodes: [
          ep('e1', ['A', 'B'])
        ],
        onSpeak: (text, rate, role) async => spoken.add(text),
        onStop: () async {},
        initialPauseEachLine: true,
      );
      player.play();
      await Future<void>.delayed(const Duration(milliseconds: 700));
      expect(spoken, ['A']);
      expect(player.playing, isFalse);
      expect(player.turnIndex, 1);
      expect(player.finished, isFalse);
      player.dispose();
    });

    test('loopLine replays the same turn until paused', () async {
      var count = 0;
      final player = RehearsePodcastPlayer(
        episodes: [
          ep('e1', ['A', 'B'])
        ],
        onSpeak: (text, rate, role) async {
          count++;
        },
        onStop: () async {},
        initialLoopLine: true,
      );
      player.play();
      await Future<void>.delayed(const Duration(milliseconds: 1200));
      expect(count, greaterThanOrEqualTo(2));
      expect(player.turnIndex, 0);
      player.pause();
      expect(player.playing, isFalse);
      player.dispose();
    });

    test('navigation and seek clamp to valid bounds', () async {
      final spoken = <String>[];
      final player = RehearsePodcastPlayer(
        episodes: [
          ep('e1', ['A', 'B']),
          ep('e2', ['C'])
        ],
        onSpeak: (text, rate, role) async => spoken.add(text),
        onStop: () async {},
        initialAutoplay: false,
      );
      player.nextTurn();
      expect(player.turnIndex, 1);
      player.nextTurn();
      expect(player.episodeIndex, 1);
      expect(player.turnIndex, 0);
      player.prevTurn();
      expect(player.episodeIndex, 0);
      expect(player.turnIndex, 1);
      player.seek(99, 99);
      expect(player.episodeIndex, 1);
      expect(player.turnIndex, 0);
      player.seek(-3, -3);
      expect(player.episodeIndex, 0);
      expect(player.turnIndex, 0);
      player.nextEpisode();
      expect(player.episodeIndex, 1);
      player.prevEpisode();
      expect(player.episodeIndex, 0);
      player.dispose();
    });

    test('rate/autoplay/shadowing/loop setters keep mutual exclusions', () {
      final player = RehearsePodcastPlayer(
        episodes: [
          ep('e1', ['A'])
        ],
        onSpeak: (text, rate, role) async {},
        onStop: () async {},
      );
      player.setRate(1.25);
      expect(player.rate, 1.25);
      player.setAutoplay(false);
      expect(player.autoplay, isFalse);
      player.setPauseEachLine(true);
      expect(player.pauseEachLine, isTrue);
      expect(player.loopLine, isFalse);
      expect(player.autoplay, isFalse);
      player.setLoopLine(true);
      expect(player.loopLine, isTrue);
      expect(player.pauseEachLine, isFalse);
      expect(player.autoplay, isFalse);
      player.dispose();
    });

    test('minimumSpeechMs follows the 100 + 6/char formula', () {
      expect(minimumSpeechMs('A', 1), closeTo(106, 0.01));
      expect(minimumSpeechMs('Hello', 1), closeTo(130, 0.01));
      expect(minimumSpeechMs('Hello', 2), closeTo(65, 0.01));
    });
  });

  group('upcomingPodcastPrefetchTexts', () {
    RehearsePodcastEpisode ep(String id, List<String> lines) =>
        RehearsePodcastEpisode(
          id: id,
          title: id,
          lessonTitle: id,
          lessonNumber: 1,
          deck: '第一册',
          track: 't',
          coachName: 'Coach',
          turns: [for (final line in lines) RehearsePodcastTurn(role: 'coach', content: line)],
        );

    test('takes the next lines in the current episode first', () {
      final episodes = [ep('e1', ['a', 'b', 'c', 'd'])];
      expect(
        upcomingPodcastPrefetchTexts(
          episodes,
          episodeIndex: 0,
          turnIndex: 1,
          window: 2,
        ),
        ['b', 'c'],
      );
    });

    test('rolls over into following episodes while autoplay is on', () {
      final episodes = [
        ep('e1', ['a', 'b']),
        ep('e2', ['c', 'd']),
      ];
      expect(
        upcomingPodcastPrefetchTexts(
          episodes,
          episodeIndex: 0,
          turnIndex: 1,
          window: 4,
        ),
        ['b', 'c', 'd'],
      );
      expect(
        upcomingPodcastPrefetchTexts(
          episodes,
          episodeIndex: 0,
          turnIndex: 1,
          window: 4,
          autoplay: false,
        ),
        ['b'],
      );
    });

    test('trims blank text and returns empty for out-of-range input', () {
      final episodes = [ep('e1', ['a', '  ', 'b'])];
      expect(
        upcomingPodcastPrefetchTexts(
          episodes,
          episodeIndex: 0,
          turnIndex: 0,
          window: 5,
        ),
        ['a', 'b'],
      );
      expect(
        upcomingPodcastPrefetchTexts(
          episodes,
          episodeIndex: 3,
          turnIndex: 0,
          window: 5,
        ),
        isEmpty,
      );
      expect(
        upcomingPodcastPrefetchTexts(
          episodes,
          episodeIndex: 0,
          turnIndex: 0,
          window: 0,
        ),
        isEmpty,
      );
    });
  });
}
