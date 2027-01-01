import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:provider/provider.dart';

import '../core/api.dart';
import '../core/config.dart';
import '../core/context_ext.dart';
import '../core/controllers.dart';
import '../core/daily_trend_cache.dart';
import '../core/format.dart';
import '../core/i18n.dart';
import '../core/models.dart';
import '../core/page_transitions.dart';
import '../core/study_queue_cache.dart';
import '../core/theme.dart';
import '../widgets/common.dart';
import '../widgets/home_diorama.dart';

class StatsScreen extends StatefulWidget {
  const StatsScreen({super.key});

  @override
  State<StatsScreen> createState() => _StatsScreenState();
}

class _StatsScreenState extends State<StatsScreen> {
  StudyQueue? _queue;
  List<DailyTrendPoint> _trend = const [];
  String? _error;

  @override
  void initState() {
    super.initState();
    _loadWithCache();
  }

  Future<void> _loadWithCache() async {
    final userId = context.read<AuthController>().user?.id;
    if (userId != null && userId.isNotEmpty) {
      final environment = AppConfig.environment.name;
      final cached = await Future.wait<Object?>([
        StudyQueueCache.load(environment: environment, userId: userId),
        DailyTrendCache.load(environment: environment, userId: userId),
      ]);
      final queue = cached[0] as StudyQueue?;
      final trend = cached[1] as List<DailyTrendPoint>?;
      if (mounted && (queue != null || trend != null)) {
        setState(() {
          _queue = queue ?? _queue;
          _trend = trend ?? _trend;
          _error = null;
        });
      }
    }
    await _load();
  }

  Future<void> _load() async {
    try {
      final api = context.read<InkApi>();
      final results = await Future.wait<Object?>([
        api.getStudyQueue(),
        api.getDailyTrend(days: 30),
      ]);
      final queue = results[0] as StudyQueue;
      final trend = results[1] as List<DailyTrendPoint>;
      if (!mounted) return;
      setState(() {
        _queue = queue;
        _trend = trend;
        _error = null;
      });
      final userId = context.read<AuthController>().user?.id;
      if (userId != null && userId.isNotEmpty) {
        final environment = AppConfig.environment.name;
        await Future.wait([
          StudyQueueCache.save(
            environment: environment,
            userId: userId,
            queue: queue,
          ),
          DailyTrendCache.save(
            environment: environment,
            userId: userId,
            trend: trend,
          ),
        ]);
      }
    } catch (error) {
      if (!mounted) return;
      setState(() => _error = error.toString());
      if (_queue != null) {
        showToast(context, '${tr('syncFailed')}: $error');
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final queue = _queue;
    final days = List.generate(7, (i) {
      final date = DateTime.now().subtract(Duration(days: 6 - i));
      return dateKey(date);
    });
    final byDate = {for (final point in _trend) point.date: point};
    final filled = days
        .map((date) =>
            byDate[date] ??
            DailyTrendPoint(date: date, reviews: 0, accuracy: 0))
        .toList();
    final maxReviews = math.max(
      1,
      filled.fold<int>(0, (max, day) => math.max(max, day.reviews)),
    );
    final totalWeekReviews =
        filled.fold<int>(0, (sum, day) => sum + day.reviews);
    final weightedAccuracy = totalWeekReviews == 0
        ? 0
        : (filled.fold<double>(
                  0,
                  (sum, day) => sum + day.accuracy * day.reviews,
                ) /
                totalWeekReviews *
                100)
            .round();
    final reviewedDates = {
      for (final point in _trend)
        if (point.reviews > 0) point.date,
    };
    var streak = 0;
    var cursor = DateTime.now();
    if (!reviewedDates.contains(dateKey(cursor))) {
      cursor = cursor.subtract(const Duration(days: 1));
    }
    while (reviewedDates.contains(dateKey(cursor))) {
      streak += 1;
      cursor = cursor.subtract(const Duration(days: 1));
    }

    return Stack(
      children: [
        const Positioned.fill(child: HomeBackdrop()),
        SafeArea(
          bottom: false,
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Padding(
                padding: const EdgeInsets.fromLTRB(18, 4, 18, 10),
                child: Text(
                  tr('tabStats'),
                  style: serifText(
                    fontSize: 22,
                    fontWeight: FontWeight.w800,
                    color: c.ink,
                    height: 1.2,
                  ),
                ),
              ),
              Expanded(
                child: CozySwitcher(
                  duration: const Duration(milliseconds: 300),
                  fit: StackFit.expand,
                  child: queue == null && _error == null
                      ? const LoadingView(key: ValueKey('stats-loading'))
                      : RefreshIndicator(
                          key: const ValueKey('stats-content'),
                          color: c.accent,
                          onRefresh: _load,
                          child: ListView(
                            padding: const EdgeInsets.fromLTRB(20, 0, 20, 150),
                            children: [
                              if (_error != null && queue == null)
                                Padding(
                                  padding: const EdgeInsets.only(top: 60),
                                  child: Text(
                                    _error!,
                                    textAlign: TextAlign.center,
                                    style: TextStyle(
                                        color: c.accent, fontSize: 13),
                                  ),
                                )
                              else if (queue != null) ...[
                                Container(
                                  padding: const EdgeInsets.all(20),
                                  decoration: BoxDecoration(
                                    color: Color.alphaBlend(
                                      c.amberSoft,
                                      c.card,
                                    ),
                                    borderRadius: BorderRadius.circular(22),
                                    border: Border.all(color: c.noticeBorder),
                                    boxShadow: [
                                      BoxShadow(
                                        color: c.shadow.withOpacity(
                                          c.shadowOpacity * 0.55,
                                        ),
                                        blurRadius: 16,
                                        offset: const Offset(0, 8),
                                      ),
                                    ],
                                  ),
                                  child: Row(
                                    children: [
                                      Container(
                                        width: 56,
                                        height: 56,
                                        decoration: BoxDecoration(
                                          shape: BoxShape.circle,
                                          color: c.amber.withOpacity(0.18),
                                        ),
                                        child: Icon(
                                          Icons.auto_awesome,
                                          color: c.amberDeep,
                                          size: 25,
                                        ),
                                      ),
                                      const SizedBox(width: 16),
                                      Column(
                                        crossAxisAlignment:
                                            CrossAxisAlignment.start,
                                        children: [
                                          Text(
                                            '$streak',
                                            style: serifText(
                                              fontSize: 28,
                                              fontWeight: FontWeight.w800,
                                              color: c.amberDeep,
                                            ),
                                          ),
                                          const SizedBox(height: 2),
                                          Text(
                                            tr('streakDays', {'days': streak}),
                                            style: TextStyle(
                                              fontSize: 12,
                                              color: c.amberDeep,
                                            ),
                                          ),
                                        ],
                                      ),
                                    ],
                                  ),
                                ),
                                const SizedBox(height: 16),
                                LayoutBuilder(
                                  builder: (context, constraints) {
                                    final width =
                                        (constraints.maxWidth - 10) / 2;
                                    final items = [
                                      (queue.totalCards, tr('totalWords')),
                                      (queue.newCount, tr('new')),
                                      (queue.todayReviewed, tr('todayReview')),
                                      (queue.dueCount, tr('due')),
                                    ];
                                    return Wrap(
                                      spacing: 10,
                                      runSpacing: 10,
                                      children: items
                                          .map(
                                            (item) => Container(
                                              width: width,
                                              padding: const EdgeInsets.all(15),
                                              decoration: BoxDecoration(
                                                color: c.card,
                                                borderRadius:
                                                    BorderRadius.circular(20),
                                                border: Border.all(
                                                  color: c.cardBorder,
                                                ),
                                                boxShadow: [
                                                  BoxShadow(
                                                    color: c.shadow.withOpacity(
                                                      c.shadowOpacity * 0.4,
                                                    ),
                                                    blurRadius: 12,
                                                    offset: const Offset(0, 5),
                                                  ),
                                                ],
                                              ),
                                              child: Column(
                                                crossAxisAlignment:
                                                    CrossAxisAlignment.start,
                                                children: [
                                                  Text(
                                                    '${item.$1}',
                                                    style: TextStyle(
                                                      fontSize: 24,
                                                      fontWeight:
                                                          FontWeight.w800,
                                                      color: c.ink,
                                                    ),
                                                  ),
                                                  const SizedBox(height: 4),
                                                  Text(
                                                    item.$2,
                                                    style: TextStyle(
                                                      fontSize: 12,
                                                      fontWeight:
                                                          FontWeight.w600,
                                                      color: c.inkLight,
                                                    ),
                                                  ),
                                                ],
                                              ),
                                            ),
                                          )
                                          .toList(),
                                    );
                                  },
                                ),
                                const SizedBox(height: 16),
                                Container(
                                  padding: const EdgeInsets.all(20),
                                  decoration: BoxDecoration(
                                    color: c.card,
                                    borderRadius: BorderRadius.circular(20),
                                    border: Border.all(color: c.cardBorder),
                                    boxShadow: [
                                      BoxShadow(
                                        color: c.shadow.withOpacity(
                                          c.shadowOpacity * 0.4,
                                        ),
                                        blurRadius: 14,
                                        offset: const Offset(0, 6),
                                      ),
                                    ],
                                  ),
                                  child: Column(
                                    crossAxisAlignment:
                                        CrossAxisAlignment.start,
                                    children: [
                                      Row(
                                        mainAxisAlignment:
                                            MainAxisAlignment.spaceBetween,
                                        children: [
                                          Text(
                                            tr('weekTrend'),
                                            style: TextStyle(
                                              fontSize: 14,
                                              fontWeight: FontWeight.w800,
                                              color: c.ink,
                                            ),
                                          ),
                                          Text(
                                            '${tr('accuracy')} $weightedAccuracy%',
                                            style: TextStyle(
                                              fontSize: 12,
                                              fontWeight: FontWeight.w600,
                                              color: c.accent,
                                            ),
                                          ),
                                        ],
                                      ),
                                      const SizedBox(height: 16),
                                      SizedBox(
                                        height: 124,
                                        child: Row(
                                          crossAxisAlignment:
                                              CrossAxisAlignment.end,
                                          children: filled.map((day) {
                                            final ratio =
                                                day.reviews / maxReviews;
                                            final barHeight =
                                                math.max(4.0, ratio * 80);
                                            return Expanded(
                                              child: Column(
                                                mainAxisAlignment:
                                                    MainAxisAlignment.end,
                                                children: [
                                                  if (day.reviews > 0)
                                                    Padding(
                                                      padding:
                                                          const EdgeInsets.only(
                                                              bottom: 4),
                                                      child: Text(
                                                        '${day.reviews}',
                                                        style: TextStyle(
                                                          fontSize: 10,
                                                          color: c.inkMuted,
                                                        ),
                                                      ),
                                                    ),
                                                  Container(
                                                    width: 22,
                                                    height: barHeight,
                                                    decoration: BoxDecoration(
                                                      color: day.reviews > 0
                                                          ? c.progressBar
                                                          : c.line,
                                                      borderRadius:
                                                          BorderRadius.circular(
                                                              999),
                                                    ),
                                                  ),
                                                  const SizedBox(height: 6),
                                                  Text(
                                                    day.date.length >= 10
                                                        ? day.date.substring(5)
                                                        : day.date,
                                                    style: TextStyle(
                                                      fontSize: 10,
                                                      color: c.inkMuted,
                                                    ),
                                                  ),
                                                ],
                                              ),
                                            );
                                          }).toList(),
                                        ),
                                      ),
                                    ],
                                  ),
                                ),
                                const SizedBox(height: 28),
                                Text(
                                  tr('quote'),
                                  textAlign: TextAlign.center,
                                  style: serifText(
                                    fontSize: 13,
                                    color: c.inkMuted,
                                  ),
                                ),
                              ],
                            ],
                          ),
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
