import 'rehearse_podcast.dart';
import 'storage.dart';

/// Value object for the course-podcast player preferences. Owns the
/// invariants between rate, autoplay, pause-each-line and loop-line so every
/// caller (screen, settings sheet, tests) agrees on how they combine.
class PodcastPrefs {
  const PodcastPrefs({
    this.rate = 1.0,
    this.autoplay = true,
    this.pauseEachLine = false,
    this.loopLine = false,
    this.translationEnabled = true,
  });

  final double rate;
  final bool autoplay;
  final bool pauseEachLine;
  final bool loopLine;
  final bool translationEnabled;

  static const defaults = PodcastPrefs();
  static const double minRate = 0.5;
  static const double maxRate = 2.0;

  /// Parses the persisted string values (`'1'` / `'0'` flags and a decimal
  /// rate). Unknown or invalid values fall back to [defaults].
  factory PodcastPrefs.fromStorage(Map<String, String?> values) {
    final rateRaw = values[PodcastPrefsStore.rateKey];
    final parsedRate = double.tryParse(rateRaw ?? '');
    final rate =
        parsedRate != null && parsedRate >= minRate && parsedRate <= maxRate
            ? parsedRate
            : defaults.rate;
    bool flag(String? raw, bool fallback) {
      if (raw == '1') return true;
      if (raw == '0') return false;
      return fallback;
    }

    return PodcastPrefs(
      rate: rate,
      autoplay: flag(values[PodcastPrefsStore.autoplayKey], defaults.autoplay),
      pauseEachLine: flag(
        values[PodcastPrefsStore.pauseEachLineKey],
        defaults.pauseEachLine,
      ),
      loopLine: flag(values[PodcastPrefsStore.loopLineKey], defaults.loopLine),
      translationEnabled: flag(
        values[PodcastPrefsStore.translationKey],
        defaults.translationEnabled,
      ),
    );
  }

  Map<String, String> toStorage() => {
        PodcastPrefsStore.rateKey: '$rate',
        PodcastPrefsStore.autoplayKey: autoplay ? '1' : '0',
        PodcastPrefsStore.pauseEachLineKey: pauseEachLine ? '1' : '0',
        PodcastPrefsStore.loopLineKey: loopLine ? '1' : '0',
        PodcastPrefsStore.translationKey: translationEnabled ? '1' : '0',
      };

  PodcastPrefs copyWith({
    double? rate,
    bool? autoplay,
    bool? pauseEachLine,
    bool? loopLine,
    bool? translationEnabled,
  }) =>
      PodcastPrefs(
        rate: rate ?? this.rate,
        autoplay: autoplay ?? this.autoplay,
        pauseEachLine: pauseEachLine ?? this.pauseEachLine,
        loopLine: loopLine ?? this.loopLine,
        translationEnabled: translationEnabled ?? this.translationEnabled,
      );

  PodcastPrefs withRate(double value) =>
      copyWith(rate: value.clamp(minRate, maxRate).toDouble());

  PodcastPrefs withAutoplay(bool value) => copyWith(autoplay: value);

  PodcastPrefs withPauseEachLine(bool value) {
    if (!value) return copyWith(pauseEachLine: false);
    return copyWith(pauseEachLine: true, loopLine: false, autoplay: false);
  }

  PodcastPrefs withLoopLine(bool value) {
    if (!value) return copyWith(loopLine: false);
    return copyWith(loopLine: true, pauseEachLine: false, autoplay: false);
  }

  PodcastPrefs withTranslationEnabled(bool value) =>
      copyWith(translationEnabled: value);
}

/// Owns the persisted keys for [PodcastPrefs]; nothing else in the app reads
/// or writes these keys directly.
class PodcastPrefsStore {
  PodcastPrefsStore._();

  static const rateKey = 'podcast_rate';
  static const autoplayKey = 'podcast_autoplay';
  static const pauseEachLineKey = 'podcast_pause_each_line';
  static const loopLineKey = 'podcast_loop_line';
  static const translationKey = 'podcast_translation_enabled';

  static Future<PodcastPrefs> load() async {
    final values = await Future.wait([
      AppStorage.getString(rateKey),
      AppStorage.getString(autoplayKey),
      AppStorage.getString(pauseEachLineKey),
      AppStorage.getString(loopLineKey),
      AppStorage.getString(translationKey),
    ]);
    return PodcastPrefs.fromStorage({
      rateKey: values[0],
      autoplayKey: values[1],
      pauseEachLineKey: values[2],
      loopLineKey: values[3],
      translationKey: values[4],
    });
  }

  static Future<void> save(PodcastPrefs prefs) async {
    final entries = prefs.toStorage().entries;
    await Future.wait([
      for (final entry in entries) AppStorage.setString(entry.key, entry.value),
    ]);
  }
}

/// Applies stored preferences to a [RehearsePodcastPlayer] in the order that
/// preserves the mutual exclusions (pauseEachLine / loopLine force autoplay
/// off).
void applyPodcastPrefsToPlayer(
    RehearsePodcastPlayer player, PodcastPrefs prefs) {
  player.setRate(prefs.rate);
  player.setAutoplay(prefs.autoplay);
  if (prefs.pauseEachLine) player.setPauseEachLine(true);
  if (prefs.loopLine) player.setLoopLine(true);
}
