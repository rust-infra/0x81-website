import 'dart:async';

import 'package:flutter/material.dart';
import 'package:provider/provider.dart';

import '../core/api.dart';
import '../core/config.dart';
import '../core/context_ext.dart';
import '../core/controllers.dart';
import '../core/i18n.dart';
import '../core/models.dart';
import '../core/page_transitions.dart';
import '../core/study_queue_cache.dart';
import '../core/theme.dart';
import '../widgets/common.dart';
import '../widgets/cozy_ui.dart';
import '../widgets/home_diorama.dart';
import 'coach_screen.dart';
import 'decks_screen.dart';
import 'podcast_screen.dart';
import 'stats_screen.dart';
import 'study_screen.dart';

const _dailyWords = [
  'concurrency',
  'idempotent',
  'eventual consistency',
  'backpressure',
  'memory safety',
];

const _journalMonthsEn = [
  'JAN',
  'FEB',
  'MAR',
  'APR',
  'MAY',
  'JUN',
  'JUL',
  'AUG',
  'SEP',
  'OCT',
  'NOV',
  'DEC',
];

String _journalDate(DateTime date, String lang) {
  if (lang == 'zh-CN') return '${date.month}月${date.day}日 · ${date.year}';
  final month = _journalMonthsEn[(date.month - 1) % 12];
  final day = date.day.toString().padLeft(2, '0');
  return '$month $day · ${date.year}';
}

class HomeScreen extends StatefulWidget {
  const HomeScreen({
    super.key,
    this.podcastEnabled = true,
    this.onSelectTab,
  });

  final bool podcastEnabled;
  final ValueChanged<String>? onSelectTab;

  @override
  State<HomeScreen> createState() => _HomeScreenState();
}

class _HomeScreenState extends State<HomeScreen> {
  StudyQueue? _queue;
  String? _error;
  int _wordIndex = 0;
  Timer? _wordTimer;

  @override
  void initState() {
    super.initState();
    _loadWithCache();
    _wordTimer = Timer.periodic(const Duration(seconds: 3), (_) {
      if (mounted) {
        setState(() => _wordIndex = (_wordIndex + 1) % _dailyWords.length);
      }
    });
  }

  @override
  void dispose() {
    _wordTimer?.cancel();
    super.dispose();
  }

  Future<void> _loadWithCache() async {
    final userId = context.read<AuthController>().user?.id;
    if (userId != null && userId.isNotEmpty) {
      final cached = await StudyQueueCache.load(
        environment: AppConfig.environment.name,
        userId: userId,
      );
      if (cached != null && mounted) {
        setState(() {
          _queue = cached;
          _error = null;
        });
      }
    }
    await _load();
  }

  Future<void> _load() async {
    try {
      final queue = await context.read<InkApi>().getStudyQueue();
      if (!mounted) return;
      setState(() {
        _queue = queue;
        _error = null;
      });
      final userId = context.read<AuthController>().user?.id;
      if (userId != null && userId.isNotEmpty) {
        await StudyQueueCache.save(
          environment: AppConfig.environment.name,
          userId: userId,
          queue: queue,
        );
      }
    } catch (error) {
      if (!mounted) return;
      setState(() => _error = error.toString());
      if (_queue != null) {
        showToast(context, '${tr('syncFailed')}: $error');
      }
    }
  }

  Future<void> _openDecks() async {
    await Navigator.of(context).push(
      CozyPageRoute(builder: (_) => const DecksScreen()),
    );
    if (mounted) _load();
  }

  Future<void> _openStudy(StudyQueue queue) async {
    if (queue.cards.isEmpty) {
      await _openDecks();
      return;
    }
    final deckId = queue.cards.first.card.deckId;
    await Navigator.of(context).push(
      CozyPageRoute(builder: (_) => StudyScreen(deckId: deckId)),
    );
    if (mounted) _load();
  }

  Future<void> _openStats() async {
    await Navigator.of(context).push(
      CozyPageRoute(builder: (_) => const StatsScreen()),
    );
    if (mounted) _load();
  }

  void _selectTab(String key) {
    final onSelectTab = widget.onSelectTab;
    if (onSelectTab != null) {
      onSelectTab(key);
      return;
    }
    switch (key) {
      case 'coach':
        unawaited(
          Navigator.of(context).push(
            CozyPageRoute(builder: (_) => const CoachScreen()),
          ),
        );
        break;
      case 'podcast':
        unawaited(
          Navigator.of(context).push(
            CozyPageRoute(builder: (_) => const PodcastScreen()),
          ),
        );
        break;
      case 'stats':
        unawaited(_openStats());
        break;
    }
  }

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final lang = context.langCode;
    final queue = _queue;
    final loading = queue == null && _error == null;
    final largeText = MediaQuery.textScalerOf(context).scale(1) >= 1.3;

    return Stack(
      children: [
        const Positioned.fill(child: HomeBackdrop()),
        SafeArea(
          bottom: false,
          child: CozySwitcher(
            duration: const Duration(milliseconds: 320),
            offset: const Offset(0, 0.015),
            scale: 1,
            fit: StackFit.expand,
            child: loading
                ? const Column(
                    key: ValueKey('home-loading'),
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: [
                      Padding(
                        padding: EdgeInsets.fromLTRB(18, 2, 18, 10),
                        child: _Masthead(queue: null),
                      ),
                      Expanded(child: LoadingView()),
                    ],
                  )
                : RefreshIndicator(
                    key: ValueKey(
                      queue == null ? 'home-error' : 'home-content',
                    ),
                    color: c.accent,
                    onRefresh: _load,
                    child: ListView(
                      padding: const EdgeInsets.fromLTRB(18, 2, 18, 150),
                      children: [
                        _Masthead(queue: queue),
                        const SizedBox(height: 14),
                        if (queue == null)
                          _ErrorCard(
                            error: _error ?? '',
                            onRetry: _load,
                          )
                        else ...[
                          _HeroCard(
                            queue: queue,
                            word: _dailyWords[_wordIndex],
                            wordIndex: _wordIndex,
                            onLearn: () => unawaited(_openStudy(queue)),
                          ),
                          SectionHeading(
                            title: tr('coachWaysToPractice'),
                            meta: tr('coachPracticeWaysCount', {
                              'count': widget.podcastEnabled ? 3 : 2,
                            }),
                            large: largeText,
                          ),
                          _ModeRow(
                            showPodcast: widget.podcastEnabled,
                            onCoach: () => _selectTab('coach'),
                            onDecks: () => unawaited(_openDecks()),
                            onPodcast: () => _selectTab('podcast'),
                          ),
                          SectionHeading(
                            title: tr('learningJournal'),
                            action: tr('tabStats'),
                            onAction: () => _selectTab('stats'),
                            withArrow: true,
                            large: largeText,
                          ),
                          _JournalRow(
                            queue: queue,
                            lang: lang,
                            onDecks: () => unawaited(_openDecks()),
                            onStats: () => _selectTab('stats'),
                          ),
                        ],
                      ],
                    ),
                  ),
          ),
        ),
        Positioned(
          left: 0,
          right: 0,
          bottom: 0,
          child: HomeBottomFade(color: c.paper),
        ),
      ],
    );
  }
}

class _Masthead extends StatelessWidget {
  const _Masthead({required this.queue});

  final StudyQueue? queue;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    return Row(
      children: [
        const BrandMark(),
        const SizedBox(width: 10),
        Expanded(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(
                'InkSpeak',
                style: serifText(
                  fontSize: 22,
                  fontWeight: FontWeight.w800,
                  color: c.ink,
                  height: 1.05,
                  letterSpacing: 0.2,
                ),
              ),
              const SizedBox(height: 2),
              Text(
                tr('homeSubtitle'),
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(
                  fontSize: 10,
                  height: 1.35,
                  fontWeight: FontWeight.w700,
                  color: c.inkMuted,
                ),
              ),
            ],
          ),
        ),
        const SizedBox(width: 8),
        QuotaPill(
          label: tr('todayReview'),
          value: queue?.todayReviewed,
          icon: Icons.auto_awesome_rounded,
        ),
      ],
    );
  }
}

class _ErrorCard extends StatelessWidget {
  const _ErrorCard({required this.error, required this.onRetry});

  final String error;
  final VoidCallback onRetry;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    return Container(
      padding: const EdgeInsets.all(20),
      decoration: BoxDecoration(
        color: c.card,
        borderRadius: BorderRadius.circular(24),
        border: Border.all(color: c.cardBorder),
      ),
      child: Column(
        children: [
          Container(
            width: 48,
            height: 48,
            alignment: Alignment.center,
            decoration: BoxDecoration(
              color: c.accentSoft,
              shape: BoxShape.circle,
            ),
            child: Icon(Icons.cloud_off_rounded, color: c.accentDeep, size: 22),
          ),
          const SizedBox(height: 12),
          Text(
            error,
            textAlign: TextAlign.center,
            style: TextStyle(
              color: c.inkLight,
              fontSize: 12.5,
              height: 1.45,
            ),
          ),
          const SizedBox(height: 14),
          SizedBox(
            width: 150,
            child: SecondaryButton(label: tr('coachRetry'), onPressed: onRetry),
          ),
        ],
      ),
    );
  }
}

class _HeroCard extends StatelessWidget {
  const _HeroCard({
    required this.queue,
    required this.word,
    required this.wordIndex,
    required this.onLearn,
  });

  final StudyQueue queue;
  final String word;
  final int wordIndex;
  final VoidCallback onLearn;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final reduceMotion = MediaQuery.of(context).disableAnimations;
    final due = queue.dueCount;
    final todayTotal = queue.todayReviewed + due;
    final ratio = todayTotal <= 0
        ? 0.0
        : (queue.todayReviewed / todayTotal).clamp(0.0, 1.0).toDouble();
    const nodes = 8;
    final filled = (ratio * nodes).round().clamp(0, nodes).toInt();
    final percent = (ratio * 100).round();

    return Container(
      clipBehavior: Clip.antiAlias,
      decoration: BoxDecoration(
        borderRadius: BorderRadius.circular(28),
        gradient: LinearGradient(
          begin: Alignment.topCenter,
          end: Alignment.bottomCenter,
          colors: [
            c.card,
            c.card,
            Color.alphaBlend(c.amberSoft, c.card),
          ],
          stops: const [0, 0.52, 1],
        ),
        border: Border.all(color: c.cardBorder),
        boxShadow: [
          BoxShadow(
            color: c.shadow.withOpacity(c.shadowOpacity),
            blurRadius: 30,
            offset: const Offset(0, 14),
          ),
        ],
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          AspectRatio(
            aspectRatio: 2,
            child: Stack(
              fit: StackFit.expand,
              children: [
                HomeDiorama(dusk: due == 0),
                Positioned(
                  top: 12,
                  left: 12,
                  child: _HeroBadge(
                    active: due > 0,
                    reduceMotion: reduceMotion,
                  ),
                ),
              ],
            ),
          ),
          Padding(
            padding: const EdgeInsets.fromLTRB(16, 11, 16, 14),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                AnimatedSwitcher(
                  duration: reduceMotion
                      ? Duration.zero
                      : const Duration(milliseconds: 320),
                  switchInCurve: Curves.easeOut,
                  switchOutCurve: Curves.easeIn,
                  layoutBuilder: (currentChild, previousChildren) => Stack(
                    alignment: Alignment.centerLeft,
                    children: [
                      ...previousChildren,
                      if (currentChild != null) currentChild,
                    ],
                  ),
                  child: HeroTitle(
                    key: ValueKey(wordIndex),
                    title: '${tr('todayFocus')} · $word',
                  ),
                ),
                const SizedBox(height: 5),
                Text(
                  due > 0 ? tr('dailyDue', {'count': due}) : tr('dailyDone'),
                  style: TextStyle(
                    fontSize: 12,
                    height: 1.55,
                    fontWeight: FontWeight.w500,
                    color: c.inkLight,
                  ),
                ),
                const SizedBox(height: 9),
                Wrap(
                  spacing: 6,
                  runSpacing: 6,
                  children: [
                    _HeroStat(
                      icon: Icons.schedule_rounded,
                      label: '${tr('due')} $due',
                      background: c.amberSoft,
                      color: c.amberDeep,
                    ),
                    _HeroStat(
                      icon: Icons.auto_awesome_rounded,
                      label: '${tr('new')} ${queue.newCount}',
                      background: c.skySoft,
                      color: c.skyDeep,
                    ),
                    _HeroStat(
                      dot: true,
                      label: '${tr('todayReview')} ${queue.todayReviewed}',
                      background: c.sageSoft,
                      color: c.sageDeep,
                    ),
                  ],
                ),
                const SizedBox(height: 11),
                Row(
                  children: [
                    Expanded(
                      child: Text(
                        '${tr('todayReview')} ${queue.todayReviewed} / $todayTotal',
                        style: TextStyle(
                          fontSize: 10.5,
                          height: 1.4,
                          fontWeight: FontWeight.w700,
                          color: c.inkLight,
                        ),
                      ),
                    ),
                    if (todayTotal > 0)
                      Container(
                        padding: const EdgeInsets.symmetric(
                          horizontal: 8,
                          vertical: 2,
                        ),
                        decoration: BoxDecoration(
                          color: c.accentSoft,
                          borderRadius: BorderRadius.circular(999),
                        ),
                        child: Text(
                          '$percent%',
                          style: TextStyle(
                            fontSize: 10.5,
                            height: 1.35,
                            fontWeight: FontWeight.w800,
                            color: c.accentDeep,
                          ),
                        ),
                      ),
                  ],
                ),
                const SizedBox(height: 6),
                RouteProgress(nodes: nodes, filled: filled),
                const SizedBox(height: 11),
                const _Perforation(),
                const SizedBox(height: 9),
                _HeroCta(label: tr('startStudy'), onTap: onLearn),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

class _HeroBadge extends StatelessWidget {
  const _HeroBadge({required this.active, required this.reduceMotion});

  final bool active;
  final bool reduceMotion;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    return Container(
      constraints: const BoxConstraints(minHeight: 27),
      padding: const EdgeInsets.fromLTRB(9, 4, 11, 4),
      decoration: BoxDecoration(
        color: c.glassBg,
        borderRadius: BorderRadius.circular(999),
        border: Border.all(color: c.glassBorder),
        boxShadow: [
          BoxShadow(
            color: c.shadow.withOpacity(0.16),
            blurRadius: 8,
            offset: const Offset(0, 4),
          ),
        ],
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          if (active)
            PulseDot(color: c.accent, reduceMotion: reduceMotion)
          else
            Icon(Icons.auto_awesome_rounded, size: 11, color: c.accent),
          const SizedBox(width: 6),
          Text(
            tr('dailyRequired'),
            style: TextStyle(
              fontSize: 10.5,
              height: 1.3,
              fontWeight: FontWeight.w800,
              letterSpacing: 0.2,
              color: c.ink,
            ),
          ),
        ],
      ),
    );
  }
}

class _HeroStat extends StatelessWidget {
  const _HeroStat({
    required this.label,
    required this.background,
    required this.color,
    this.icon,
    this.dot = false,
  });

  final String label;
  final Color background;
  final Color color;
  final IconData? icon;
  final bool dot;

  @override
  Widget build(BuildContext context) {
    return Container(
      constraints: const BoxConstraints(minHeight: 28),
      padding: const EdgeInsets.symmetric(horizontal: 9, vertical: 5),
      decoration: BoxDecoration(
        color: background,
        borderRadius: BorderRadius.circular(999),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          if (dot)
            Container(
              width: 7,
              height: 7,
              decoration: BoxDecoration(color: color, shape: BoxShape.circle),
            )
          else if (icon != null)
            Icon(icon, size: 13, color: color),
          const SizedBox(width: 5),
          Text(
            label,
            style: TextStyle(
              fontSize: 10.5,
              height: 1.35,
              fontWeight: FontWeight.w800,
              color: color,
            ),
          ),
        ],
      ),
    );
  }
}

class _Perforation extends StatelessWidget {
  const _Perforation();

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    Widget notch() => Container(
          width: 15,
          height: 15,
          decoration: BoxDecoration(color: c.paper, shape: BoxShape.circle),
        );
    return SizedBox(
      height: 14,
      child: Stack(
        clipBehavior: Clip.none,
        alignment: Alignment.center,
        children: [
          DashedRule(color: c.perforation),
          Positioned(left: -23.5, top: -0.5, child: notch()),
          Positioned(right: -23.5, top: -0.5, child: notch()),
        ],
      ),
    );
  }
}

class _HeroCta extends StatelessWidget {
  const _HeroCta({required this.label, required this.onTap});

  final String label;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    return CozyPressable(
      onTap: onTap,
      scaleTo: 0.985,
      semanticLabel: label,
      child: Container(
        constraints: const BoxConstraints(minHeight: 47),
        padding: const EdgeInsets.symmetric(vertical: 12, horizontal: 18),
        decoration: BoxDecoration(
          color: c.ctaBg,
          borderRadius: BorderRadius.circular(999),
          boxShadow: [
            BoxShadow(
              color: c.shadow.withOpacity(c.isDark ? 0.35 : 0.18),
              blurRadius: 10,
              offset: const Offset(0, 6),
            ),
          ],
        ),
        child: Row(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            Text(
              label,
              style: TextStyle(
                fontSize: 14,
                height: 1.35,
                fontWeight: FontWeight.w800,
                letterSpacing: 0.2,
                color: c.ctaText,
              ),
            ),
            const SizedBox(width: 8),
            Icon(Icons.arrow_forward_rounded, size: 16, color: c.ctaText),
          ],
        ),
      ),
    );
  }
}

class _ModeRow extends StatelessWidget {
  const _ModeRow({
    required this.showPodcast,
    required this.onCoach,
    required this.onDecks,
    required this.onPodcast,
  });

  final bool showPodcast;
  final VoidCallback onCoach;
  final VoidCallback onDecks;
  final VoidCallback onPodcast;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final large = MediaQuery.textScalerOf(context).scale(1) >= 1.3;
    final tiles = [
      ModeTile(
        wide: large,
        icon: Icons.record_voice_over_rounded,
        iconBg: c.accentSoft,
        iconColor: c.accentDeep,
        background: c.mode1Bg,
        title: tr('coachPageTitle'),
        desc: tr('homeCoachDesc'),
        onTap: onCoach,
      ),
      ModeTile(
        wide: large,
        icon: Icons.style_rounded,
        iconBg: c.skySoft,
        iconColor: c.skyDeep,
        background: c.mode2Bg,
        title: tr('tabDecks'),
        desc: tr('homeDecksDesc'),
        onTap: onDecks,
      ),
      if (showPodcast)
        ModeTile(
          wide: large,
          icon: Icons.headphones_rounded,
          iconBg: c.violetSoft,
          iconColor: c.violetDeep,
          background: c.mode3Bg,
          title: tr('podcastTitle'),
          desc: tr('coachModePodcastShort'),
          onTap: onPodcast,
        ),
    ];
    if (large) {
      return Column(
        children: [
          for (var i = 0; i < tiles.length; i++) ...[
            if (i > 0) const SizedBox(height: 8),
            tiles[i],
          ],
        ],
      );
    }
    return IntrinsicHeight(
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          for (var i = 0; i < tiles.length; i++) ...[
            if (i > 0) const SizedBox(width: 8),
            Expanded(child: tiles[i]),
          ],
        ],
      ),
    );
  }
}

class _JournalRow extends StatelessWidget {
  const _JournalRow({
    required this.queue,
    required this.lang,
    required this.onDecks,
    required this.onStats,
  });

  final StudyQueue queue;
  final String lang;
  final VoidCallback onDecks;
  final VoidCallback onStats;

  @override
  Widget build(BuildContext context) {
    final unit = tr('wordUnit');
    final dateLabel = _journalDate(DateTime.now(), lang);
    final zh = lang == 'zh-CN';
    return SingleChildScrollView(
      scrollDirection: Axis.horizontal,
      clipBehavior: Clip.none,
      padding: const EdgeInsets.only(right: 4, bottom: 2),
      child: Row(
        children: [
          JournalCard(
            index: 0,
            title: tr('due'),
            dateLabel: dateLabel,
            meta: '${queue.dueCount} $unit',
            stamp: zh ? '待复习' : 'DUE',
            onTap: onDecks,
          ),
          const SizedBox(width: 9),
          JournalCard(
            index: 1,
            title: tr('new'),
            dateLabel: dateLabel,
            meta: '${queue.newCount} $unit',
            stamp: zh ? '新词' : 'NEW',
            onTap: onDecks,
          ),
          const SizedBox(width: 9),
          JournalCard(
            index: 2,
            title: tr('todayReview'),
            dateLabel: dateLabel,
            meta: '${queue.todayReviewed} $unit',
            stamp: zh ? '已练' : 'DONE',
            onTap: onStats,
          ),
          const SizedBox(width: 9),
          JournalCard(
            index: 3,
            title: tr('totalWords'),
            dateLabel: dateLabel,
            meta: '${queue.totalCards} $unit',
            stamp: zh ? '词库' : 'ALL',
            onTap: onDecks,
          ),
        ],
      ),
    );
  }
}
