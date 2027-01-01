import 'dart:async';

import 'package:flutter/material.dart';
import 'package:provider/provider.dart';

import '../core/context_ext.dart';
import '../core/controllers.dart';
import '../core/i18n.dart';
import '../core/page_transitions.dart';
import '../core/rehearse_podcast.dart';
import '../core/speech_service.dart';
import '../core/voices.dart';
import '../widgets/common.dart';
import '../widgets/cozy_ui.dart';
import '../widgets/home_diorama.dart';
import 'rehearse_podcast_player_screen.dart';
import 'youtube_podcast_screen.dart';

const _deck1 = '第一册';
const _deck2 = '第二册';

class _EpisodeGroup {
  const _EpisodeGroup({
    required this.key,
    required this.title,
    required this.chinese,
    required this.number,
    required this.track,
    required this.items,
  });

  final String key;
  final String title;
  final String chinese;
  final int number;
  final String track;
  final List<RehearsePodcastEpisode> items;
}

/// Rehearse course-podcast library: deck switch, resume card, per-lesson
/// episode groups and the speech/audio-cache card.
class PodcastScreen extends StatefulWidget {
  const PodcastScreen({super.key});

  @override
  State<PodcastScreen> createState() => _PodcastScreenState();
}

class _PodcastScreenState extends State<PodcastScreen> {
  String _deck = _deck1;
  List<RehearsePodcastEpisode> _episodes = const [];
  RehearsePodcastProgress? _resume;
  bool _loadingResume = true;

  @override
  void initState() {
    super.initState();
    _episodes = buildRehearsePodcastEpisodes(_deck);
    unawaited(_loadResume());
  }

  Future<void> _loadResume() async {
    final deck = _deck;
    RehearsePodcastProgress? progress;
    try {
      progress = await loadRehearsePodcastProgress(deck);
    } catch (_) {
      progress = null;
    }
    if (!mounted || deck != _deck) return;
    setState(() {
      _resume = progress;
      _loadingResume = false;
    });
  }

  RehearsePodcastEpisode? get _resumeEpisode {
    final resume = _resume;
    if (resume == null) return null;
    for (final episode in _episodes) {
      if (episode.id == resume.episodeId) return episode;
    }
    if (resume.episodeIndex >= 0 && resume.episodeIndex < _episodes.length) {
      return _episodes[resume.episodeIndex];
    }
    return null;
  }

  void _switchDeck(String next) {
    if (next == _deck) return;
    setState(() {
      _deck = next;
      _episodes = buildRehearsePodcastEpisodes(next);
      _resume = null;
      _loadingResume = true;
    });
    unawaited(_loadResume());
  }

  Future<void> _open(RehearsePodcastEpisode episode, {int turn = 0}) async {
    final episodeIndex = _episodes.indexWhere((e) => e.id == episode.id);
    if (episodeIndex >= 0) {
      final texts = upcomingPodcastPrefetchTexts(
        _episodes,
        episodeIndex: episodeIndex,
        turnIndex: turn,
        window: 6,
      );
      if (texts.isNotEmpty) {
        unawaited(
          SpeechService.instance.prefetchSpeechBatch(
            texts,
            language: 'en-US',
            replace: true,
          ),
        );
      }
    }
    await Navigator.of(context).push(
      CozyPageRoute(
        builder: (_) => RehearsePodcastPlayerScreen(
          deck: _deck,
          episodeId: episode.id,
          initialTurn: turn,
        ),
      ),
    );
    if (mounted) unawaited(_loadResume());
  }

  List<_EpisodeGroup> _groups() {
    final out = <_EpisodeGroup>[];
    for (final episode in _episodes) {
      final key = '${episode.track}-${episode.lessonNumber}';
      if (out.isNotEmpty && out.last.key == key) {
        out.last.items.add(episode);
      } else {
        out.add(
          _EpisodeGroup(
            key: key,
            title: episode.lessonTitle,
            chinese: episode.lessonChinese,
            number: episode.lessonNumber,
            track: episode.track,
            items: [episode],
          ),
        );
      }
    }
    return out;
  }

  Future<void> _toggleCache(bool value) async {
    final controller = context.read<SpeechController>();
    await controller.update(
      controller.settings.copyWith(cacheEnabled: value),
    );
    if (!mounted) return;
    showToast(context, tr(value ? 'podcastCacheOn' : 'podcastCacheOff'));
  }

  Future<void> _clearCache() async {
    final count = await SpeechService.instance.clearAudioCache();
    if (!mounted) return;
    showToast(
      context,
      count > 0
          ? tr('podcastCacheCleared', {'count': count})
          : tr('podcastCacheEmpty'),
    );
  }

  void _openYoutubeSearch() {
    Navigator.of(context).push(
      CozyPageRoute(builder: (_) => const YoutubePodcastScreen()),
    );
  }

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final speech = context.watch<SpeechController>().settings;
    final groups = _groups();
    final resume = _resume;
    final resumeEpisode = _resumeEpisode;
    final totalMinutes =
        _episodes.fold<int>(0, (sum, episode) => sum + episode.minutes);

    return Stack(
      children: [
        const Positioned.fill(child: HomeBackdrop()),
        SafeArea(
          bottom: false,
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              ScreenHeader(
                title: tr('podcastTitle'),
                right: CozyPressable(
                  onTap: _openYoutubeSearch,
                  scaleTo: 0.92,
                  semanticLabel: tr('youtubePodcast'),
                  child: Container(
                    width: 36,
                    height: 36,
                    alignment: Alignment.center,
                    decoration: BoxDecoration(
                      color: c.card,
                      shape: BoxShape.circle,
                      border: Border.all(color: c.cardBorder),
                      boxShadow: [
                        BoxShadow(
                          color: c.shadow.withOpacity(c.shadowOpacity * 0.4),
                          blurRadius: 8,
                          offset: const Offset(0, 3),
                        ),
                      ],
                    ),
                    child: Icon(Icons.search_rounded, size: 19, color: c.ink),
                  ),
                ),
              ),
              Padding(
                padding: const EdgeInsets.fromLTRB(16, 0, 16, 10),
                child: SegmentedControl(
                  options: [
                    (key: _deck1, label: tr('englishDeck1')),
                    (key: _deck2, label: tr('englishDeck2')),
                  ],
                  value: _deck,
                  onChanged: _switchDeck,
                ),
              ),
              Expanded(
                child: CozySwitcher(
                  duration: const Duration(milliseconds: 300),
                  offset: const Offset(0, 0.025),
                  scale: 0.992,
                  fit: StackFit.expand,
                  child: _loadingResume
                      ? const LoadingView(key: ValueKey('podcast-loading'))
                      : ListView(
                          key: ValueKey('podcast-$_deck'),
                          padding: const EdgeInsets.fromLTRB(16, 0, 16, 150),
                          children: [
                            _PodcastHeroCard(
                              deckLabel: tr(
                                _deck == _deck1
                                    ? 'englishDeck1'
                                    : 'englishDeck2',
                              ),
                              totalMinutes: totalMinutes,
                              resumeEpisode: resumeEpisode,
                              progress: resume,
                              enabled: _episodes.isNotEmpty,
                              onResume: resumeEpisode == null || resume == null
                                  ? null
                                  : () => _open(
                                        resumeEpisode,
                                        turn: resume.turnIndex,
                                      ),
                              onPlayAll: _episodes.isEmpty
                                  ? null
                                  : () => _open(_episodes.first),
                            ),
                            if (groups.isEmpty)
                              Padding(
                                padding: const EdgeInsets.only(top: 48),
                                child: EmptyHint(tr('podcastEmpty')),
                              ),
                            for (final group in groups) ...[
                              const SizedBox(height: 16),
                              _LessonGroupCard(
                                group: group,
                                onOpen: _open,
                                resumeEpisodeId: resumeEpisode?.id,
                              ),
                            ],
                            const SizedBox(height: 16),
                            _CacheCard(
                              cacheEnabled: speech.cacheEnabled,
                              provider: speech.provider,
                              onToggle: (value) =>
                                  unawaited(_toggleCache(value)),
                              onClear: () => unawaited(_clearCache()),
                            ),
                          ],
                        ),
                ),
              ),
            ],
          ),
        ),
      ],
    );
  }
}

class _PodcastHeroCard extends StatelessWidget {
  const _PodcastHeroCard({
    required this.deckLabel,
    required this.totalMinutes,
    required this.resumeEpisode,
    required this.progress,
    required this.enabled,
    required this.onResume,
    required this.onPlayAll,
  });

  final String deckLabel;
  final int totalMinutes;
  final RehearsePodcastEpisode? resumeEpisode;
  final RehearsePodcastProgress? progress;
  final bool enabled;
  final VoidCallback? onResume;
  final VoidCallback? onPlayAll;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final episode = resumeEpisode;
    final hasResume = episode != null && progress != null && onResume != null;
    final parts = hasResume ? splitPodcastEpisodeTitle(episode.title) : null;
    final current = hasResume
        ? (progress!.turnIndex + 1).clamp(1, episode.turns.length)
        : 0;
    final total = hasResume ? episode.turns.length : 0;
    final progressValue = hasResume && total > 0 ? current / total : 0.0;

    return Container(
      padding: const EdgeInsets.all(12),
      decoration: BoxDecoration(
        borderRadius: BorderRadius.circular(24),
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
            color: c.shadow.withOpacity(c.shadowOpacity * 0.45),
            blurRadius: 16,
            offset: const Offset(0, 7),
          ),
        ],
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Container(
                width: 64,
                height: 64,
                decoration: BoxDecoration(
                  borderRadius: BorderRadius.circular(18),
                  border: Border.all(color: c.cardBorder),
                  boxShadow: [
                    BoxShadow(
                      color: c.shadow.withOpacity(c.shadowOpacity * 0.4),
                      blurRadius: 10,
                      offset: const Offset(0, 4),
                    ),
                  ],
                ),
                clipBehavior: Clip.antiAlias,
                child: Image.asset(
                  'assets/podcast/podcast-cover.png',
                  fit: BoxFit.cover,
                ),
              ),
              const SizedBox(width: 12),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    if (hasResume) ...[
                      Row(
                        children: [
                          Container(
                            width: 6,
                            height: 6,
                            decoration: BoxDecoration(
                              color: c.accent,
                              shape: BoxShape.circle,
                            ),
                          ),
                          const SizedBox(width: 5),
                          Text(
                            tr('podcastResume'),
                            style: TextStyle(
                              fontSize: 10.5,
                              fontWeight: FontWeight.w900,
                              letterSpacing: 0.2,
                              color: c.accentDeep,
                            ),
                          ),
                        ],
                      ),
                      const SizedBox(height: 2),
                    ],
                    Text(
                      hasResume ? parts!.title : tr('coursePodcast'),
                      maxLines: 2,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(
                        fontSize: 15,
                        height: 1.3,
                        fontWeight: FontWeight.w800,
                        color: c.ink,
                      ),
                    ),
                    Padding(
                      padding: const EdgeInsets.only(top: 2),
                      child: Text(
                        hasResume
                            ? (parts!.subtitle ?? '')
                            : tr('podcastEntryDesc'),
                        maxLines: 2,
                        overflow: TextOverflow.ellipsis,
                        style: TextStyle(
                          fontSize: 11.5,
                          height: 1.4,
                          fontWeight: FontWeight.w600,
                          color: c.inkMuted,
                        ),
                      ),
                    ),
                    const SizedBox(height: 6),
                    if (hasResume)
                      Semantics(
                        label: tr('podcastProgressLabel'),
                        value: tr('podcastLinePosition', {
                          'current': current,
                          'total': total,
                        }),
                        child: Row(
                          children: [
                            Expanded(
                              child: ClipRRect(
                                borderRadius: BorderRadius.circular(99),
                                child: LinearProgressIndicator(
                                  value: progressValue,
                                  minHeight: 4,
                                  backgroundColor: c.divider,
                                  valueColor:
                                      AlwaysStoppedAnimation<Color>(c.accent),
                                ),
                              ),
                            ),
                            const SizedBox(width: 8),
                            Text(
                              tr('podcastLinePosition', {
                                'current': current,
                                'total': total,
                              }),
                              style: TextStyle(
                                fontSize: 10,
                                fontWeight: FontWeight.w700,
                                color: c.inkMuted,
                              ),
                            ),
                          ],
                        ),
                      )
                    else
                      Text(
                        '$deckLabel · ~$totalMinutes min',
                        style: TextStyle(
                          fontSize: 10,
                          fontWeight: FontWeight.w700,
                          color: c.inkMuted,
                        ),
                      ),
                  ],
                ),
              ),
            ],
          ),
          const SizedBox(height: 12),
          Opacity(
            opacity: enabled ? 1 : 0.45,
            child: Row(
              children: [
                Expanded(
                  child: _HeroPillButton(
                    primary: true,
                    icon: Icons.play_arrow_rounded,
                    label: tr(hasResume ? 'podcastResume' : 'podcastPlayAll'),
                    onTap: enabled ? (hasResume ? onResume : onPlayAll) : null,
                  ),
                ),
                if (hasResume) ...[
                  const SizedBox(width: 8),
                  Expanded(
                    child: _HeroPillButton(
                      primary: false,
                      icon: Icons.replay_rounded,
                      label: tr('podcastPlayAllFromStart'),
                      onTap: enabled ? onPlayAll : null,
                    ),
                  ),
                ],
              ],
            ),
          ),
        ],
      ),
    );
  }
}

class _HeroPillButton extends StatelessWidget {
  const _HeroPillButton({
    required this.primary,
    required this.icon,
    required this.label,
    required this.onTap,
  });

  final bool primary;
  final IconData icon;
  final String label;
  final VoidCallback? onTap;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final bg = primary ? c.ctaBg : Colors.transparent;
    final fg = primary ? c.ctaText : c.ink;
    return CozyPressable(
      onTap: onTap,
      scaleTo: 0.98,
      semanticLabel: label,
      child: Container(
        height: 42,
        alignment: Alignment.center,
        padding: const EdgeInsets.symmetric(horizontal: 10),
        decoration: BoxDecoration(
          color: bg,
          borderRadius: BorderRadius.circular(999),
          border: primary ? null : Border.all(color: c.cardBorder),
        ),
        child: Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            Icon(icon, size: 16, color: fg),
            const SizedBox(width: 5),
            Flexible(
              child: Text(
                label,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(
                  fontSize: 12.5,
                  fontWeight: FontWeight.w800,
                  color: fg,
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }
}

class _LessonGroupCard extends StatelessWidget {
  const _LessonGroupCard({
    required this.group,
    required this.onOpen,
    this.resumeEpisodeId,
  });

  final _EpisodeGroup group;
  final Future<void> Function(RehearsePodcastEpisode episode) onOpen;
  final String? resumeEpisodeId;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final isZh = context.watch<LocaleController>().code == 'zh-CN';
    final trackPrefix = group.track == 'tech' ? '${tr('englishTech')} · ' : '';
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(2, 0, 2, 7),
          child: Row(
            children: [
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
                decoration: BoxDecoration(
                  color: c.amberSoft,
                  borderRadius: BorderRadius.circular(9),
                ),
                child: Text(
                  'Lesson ${group.number}',
                  style: TextStyle(
                    fontSize: 10,
                    fontWeight: FontWeight.w900,
                    letterSpacing: 0.2,
                    color: c.amberDeep,
                  ),
                ),
              ),
              const SizedBox(width: 8),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      '$trackPrefix${group.title}',
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(
                        fontSize: 12.5,
                        fontWeight: FontWeight.w800,
                        color: c.ink,
                      ),
                    ),
                    if (isZh && group.chinese.isNotEmpty)
                      Padding(
                        padding: const EdgeInsets.only(top: 1),
                        child: Text(
                          group.chinese,
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: TextStyle(
                            fontSize: 10.5,
                            fontWeight: FontWeight.w600,
                            color: c.inkMuted,
                          ),
                        ),
                      ),
                  ],
                ),
              ),
            ],
          ),
        ),
        Container(
          decoration: BoxDecoration(
            color: c.card,
            borderRadius: BorderRadius.circular(22),
            border: Border.all(color: c.cardBorder),
            boxShadow: [
              BoxShadow(
                color: c.shadow.withOpacity(c.shadowOpacity * 0.38),
                blurRadius: 14,
                offset: const Offset(0, 6),
              ),
            ],
          ),
          clipBehavior: Clip.antiAlias,
          padding: const EdgeInsets.symmetric(horizontal: 9),
          child: Column(
            children: [
              for (var i = 0; i < group.items.length; i++) ...[
                if (i > 0)
                  Divider(
                    height: 1,
                    thickness: 1,
                    indent: 44,
                    color: c.divider,
                  ),
                _EpisodeRow(
                  episode: group.items[i],
                  highlighted: group.items[i].id == resumeEpisodeId,
                  onTap: () => onOpen(group.items[i]),
                ),
              ],
            ],
          ),
        ),
      ],
    );
  }
}

class _EpisodeRow extends StatelessWidget {
  const _EpisodeRow({
    required this.episode,
    required this.onTap,
    this.highlighted = false,
  });

  final RehearsePodcastEpisode episode;
  final VoidCallback onTap;
  final bool highlighted;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final isZh = context.watch<LocaleController>().code == 'zh-CN';
    final parts = splitPodcastEpisodeTitle(episode.title);
    final subtitle = isZh ? parts.subtitle : null;
    return CozyPressable(
      onTap: onTap,
      scaleTo: 0.995,
      semanticLabel: subtitle == null
          ? parts.title
          : '${parts.title}, $subtitle',
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 3, vertical: 11),
        child: Row(
          children: [
            Container(
              width: 34,
              height: 34,
              alignment: Alignment.center,
              decoration: BoxDecoration(
                color: highlighted ? c.accent : c.amberSoft,
                borderRadius: BorderRadius.circular(12),
                boxShadow: highlighted
                    ? [
                        BoxShadow(
                          color: c.accent.withOpacity(0.3),
                          blurRadius: 8,
                          offset: const Offset(0, 3),
                        ),
                      ]
                    : null,
              ),
              child: Icon(
                Icons.play_arrow_rounded,
                size: 18,
                color: highlighted ? c.brandFg : c.amberDeep,
              ),
            ),
            const SizedBox(width: 10),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    parts.title,
                    maxLines: 2,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(
                      fontSize: 12.5,
                      height: 1.35,
                      fontWeight: FontWeight.w800,
                      color: c.ink,
                    ),
                  ),
                  if (subtitle != null)
                    Padding(
                      padding: const EdgeInsets.only(top: 2),
                      child: Text(
                        subtitle,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: TextStyle(
                          fontSize: 11,
                          fontWeight: FontWeight.w600,
                          color: c.inkLight,
                        ),
                      ),
                    ),
                  const SizedBox(height: 3),
                  Text(
                    '${episode.turns.length} ${tr('podcastTurns')} · ~${episode.minutes} min',
                    style: TextStyle(
                      fontSize: 10,
                      fontWeight: FontWeight.w700,
                      color: c.inkMuted,
                    ),
                  ),
                ],
              ),
            ),
            const SizedBox(width: 4),
            Icon(
              Icons.chevron_right_rounded,
              size: 18,
              color: c.inkMuted.withOpacity(0.6),
            ),
          ],
        ),
      ),
    );
  }
}

class _CacheCard extends StatelessWidget {
  const _CacheCard({
    required this.cacheEnabled,
    required this.provider,
    required this.onToggle,
    required this.onClear,
  });

  final bool cacheEnabled;
  final String provider;
  final ValueChanged<bool> onToggle;
  final VoidCallback onClear;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    return Container(
      padding: const EdgeInsets.fromLTRB(12, 12, 10, 12),
      decoration: BoxDecoration(
        color: c.card,
        borderRadius: BorderRadius.circular(20),
        border: Border.all(color: c.cardBorder),
        boxShadow: [
          BoxShadow(
            color: c.shadow.withOpacity(c.shadowOpacity * 0.32),
            blurRadius: 14,
            offset: const Offset(0, 6),
          ),
        ],
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Container(
                width: 32,
                height: 32,
                alignment: Alignment.center,
                decoration: BoxDecoration(
                  color: c.sageSoft,
                  borderRadius: BorderRadius.circular(11),
                ),
                child: Icon(
                  Icons.download_done_rounded,
                  size: 17,
                  color: c.sageDeep,
                ),
              ),
              const SizedBox(width: 10),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      tr('podcastCacheTitle'),
                      style: TextStyle(
                        fontSize: 12,
                        fontWeight: FontWeight.w900,
                        color: c.ink,
                      ),
                    ),
                    const SizedBox(height: 2),
                    Text(
                      tr('podcastCacheDesc'),
                      style: TextStyle(
                        fontSize: 10,
                        height: 1.45,
                        color: c.inkMuted,
                      ),
                    ),
                  ],
                ),
              ),
              const SizedBox(width: 6),
              Switch(
                value: cacheEnabled,
                onChanged: onToggle,
              ),
            ],
          ),
          if (VoiceCatalog.isSystem(provider))
            Padding(
              padding: const EdgeInsets.only(top: 8),
              child: Text(
                tr('podcastCacheNativeHint'),
                style: TextStyle(
                  fontSize: 10,
                  height: 1.5,
                  color: c.inkMuted,
                ),
              ),
            ),
          const SizedBox(height: 8),
          Align(
            alignment: Alignment.centerLeft,
            child: GestureDetector(
              onTap: onClear,
              behavior: HitTestBehavior.opaque,
              child: Container(
                padding:
                    const EdgeInsets.symmetric(horizontal: 12, vertical: 6),
                decoration: BoxDecoration(
                  borderRadius: BorderRadius.circular(999),
                  border: Border.all(color: c.cardBorder),
                ),
                child: Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Icon(
                      Icons.delete_outline_rounded,
                      size: 13,
                      color: c.accentDeep,
                    ),
                    const SizedBox(width: 4),
                    Text(
                      tr('podcastCacheClear'),
                      style: TextStyle(
                        fontSize: 11,
                        fontWeight: FontWeight.w800,
                        color: c.accentDeep,
                      ),
                    ),
                  ],
                ),
              ),
            ),
          ),
        ],
      ),
    );
  }
}
