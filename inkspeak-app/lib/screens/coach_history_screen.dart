import 'package:flutter/material.dart';
import 'package:provider/provider.dart';

import '../core/api.dart';
import '../core/coach_logic.dart';
import '../core/coach_storage.dart';
import '../core/context_ext.dart';
import '../core/i18n.dart';
import '../core/models.dart';
import '../core/page_transitions.dart';
import '../widgets/coach_ui.dart';
import '../widgets/common.dart';
import '../widgets/cozy_ui.dart';
import 'coach_summary_screen.dart';

class CoachHistoryScreen extends StatefulWidget {
  const CoachHistoryScreen({super.key});

  @override
  State<CoachHistoryScreen> createState() => _CoachHistoryScreenState();
}

class _CoachHistoryScreenState extends State<CoachHistoryScreen> {
  List<CoachHistoryRecord> _records = const [];
  List<CoachScenario> _scenarios = const [];
  String _filter = 'all';

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    final api = context.read<InkApi>();
    final lang = context.localeController.code;
    List<CoachScenario> presets;
    try {
      presets = await api.listCoachScenarios(lang);
    } catch (_) {
      presets = const [];
    }
    final custom = await CoachStorage.loadCustomScenarios();
    final records = await CoachStorage.loadHistory();
    if (!mounted) return;
    setState(() {
      _scenarios = [...presets, ...custom];
      _records = records;
    });
  }

  bool _isInterview(CoachHistoryRecord record) =>
      record.summary.interviewFeedback != null ||
      record.scenarioId.startsWith('interview_');

  Future<void> _remove(CoachHistoryRecord record) async {
    final title = resolveScenarioTitle(
      record.scenarioId,
      record.scenarioTitle,
      _scenarios,
    );
    final ok = await confirmDialog(
      context,
      title: tr('coachDelete'),
      message: title,
      confirmLabel: tr('coachDelete'),
      cancelLabel: tr('cancel'),
    );
    if (!ok || !mounted) return;
    await CoachStorage.deleteHistory(record.id);
    if (!mounted) return;
    setState(
        () => _records = _records.where((r) => r.id != record.id).toList());
  }

  String _dayLabel(String createdAt) {
    final date = DateTime.tryParse(createdAt)?.toLocal();
    if (date == null) return '';
    final now = DateTime.now();
    if (date.year == now.year &&
        date.month == now.month &&
        date.day == now.day) {
      return tr('coachToday');
    }
    const zh = ['一', '二', '三', '四', '五', '六', '日'];
    const en = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];
    if (context.langCode == 'zh-CN') return '周${zh[date.weekday - 1]}';
    return en[date.weekday - 1];
  }

  Widget _recordRow(CoachHistoryRecord record) {
    final interview = _isInterview(record);
    final duration =
        '${record.durationSeconds ~/ 60}:${(record.durationSeconds % 60).toString().padLeft(2, '0')}';
    return CozyRow(
      icon: interview ? Icons.record_voice_over_rounded : Icons.forum_outlined,
      tone: interview ? CozyTone.terra : CozyTone.sky,
      title: resolveScenarioTitle(
        record.scenarioId,
        record.scenarioTitle,
        _scenarios,
      ),
      subtitle:
          '${record.summary.stats.corrections} ${tr('coachCorrectionsInline')} · $duration',
      meta: '${_dayLabel(record.createdAt)} · ${tr('coachTurns', {
            'count': record.summary.stats.turns
          })}',
      badge: interview ? tr('coachFilterInterview') : null,
      badgeTone: CozyTone.terra,
      onTap: () => Navigator.of(context).push(
        CozyPageRoute(
          builder: (_) => CoachSummaryScreen(record: record),
        ),
      ),
      onLongPress: () => _remove(record),
      right: RowIconButton(
        icon: Icons.delete_outline_rounded,
        label: tr('coachDelete'),
        onTap: () => _remove(record),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final visible = _records.where((record) {
      final interview = _isInterview(record);
      if (_filter == 'coach') return !interview;
      if (_filter == 'interview') return interview;
      return true;
    }).toList();
    final weekAgo = DateTime.now().subtract(const Duration(days: 7));
    final thisWeek = visible.where((record) {
      final created = DateTime.tryParse(record.createdAt);
      return created != null && created.isAfter(weekAgo);
    }).toList();
    final earlier =
        visible.where((record) => !thisWeek.contains(record)).toList();
    final filters = [
      (key: 'all', label: tr('coachFilterAll')),
      (key: 'coach', label: tr('coachFilterCoach')),
      (key: 'interview', label: tr('coachFilterInterview')),
    ];

    return Scaffold(
      backgroundColor: c.paper,
      body: SafeArea(
        child: Column(
          children: [
            CozyHeader(
              title: tr('coachHistoryPageTitle'),
              onBack: () => Navigator.of(context).maybePop(),
            ),
            Expanded(
              child: CozySwitcher(
                duration: const Duration(milliseconds: 260),
                fit: StackFit.expand,
                child: ListView(
                  key: ValueKey('history-$_filter'),
                  padding: const EdgeInsets.fromLTRB(16, 0, 16, 40),
                  children: [
                    SingleChildScrollView(
                      scrollDirection: Axis.horizontal,
                      padding: const EdgeInsets.only(bottom: 2),
                      child: Row(
                        children: [
                          for (var i = 0; i < filters.length; i++) ...[
                            if (i > 0) const SizedBox(width: 7),
                            Builder(
                              builder: (context) {
                                final item = filters[i];
                                final active = _filter == item.key;
                                return CozyPressable(
                                  onTap: () =>
                                      setState(() => _filter = item.key),
                                  scaleTo: 0.95,
                                  semanticLabel: item.label,
                                  child: Container(
                                    padding: const EdgeInsets.symmetric(
                                      horizontal: 13,
                                      vertical: 7,
                                    ),
                                    decoration: BoxDecoration(
                                      color: active ? c.ink : c.glassBg,
                                      borderRadius: BorderRadius.circular(999),
                                      border: Border.all(
                                        color: active ? c.ink : c.line,
                                      ),
                                    ),
                                    child: Text(
                                      item.label,
                                      style: TextStyle(
                                        fontSize: 11.5,
                                        height: 1.35,
                                        fontWeight: FontWeight.w800,
                                        color: active ? c.ctaText : c.inkLight,
                                      ),
                                    ),
                                  ),
                                );
                              },
                            ),
                          ],
                        ],
                      ),
                    ),
                    const SizedBox(height: 8),
                    if (visible.isEmpty)
                      Container(
                        margin: const EdgeInsets.only(top: 16),
                        padding: const EdgeInsets.symmetric(
                          vertical: 32,
                          horizontal: 20,
                        ),
                        decoration: BoxDecoration(
                          color: c.card,
                          borderRadius: BorderRadius.circular(22),
                          border: Border.all(color: c.cardBorder),
                        ),
                        child: Column(
                          children: [
                            Container(
                              width: 52,
                              height: 52,
                              alignment: Alignment.center,
                              decoration: BoxDecoration(
                                color: c.skySoft,
                                shape: BoxShape.circle,
                              ),
                              child: Icon(
                                Icons.history_rounded,
                                color: c.skyDeep,
                                size: 24,
                              ),
                            ),
                            const SizedBox(height: 12),
                            Text(
                              tr('coachNoHistory'),
                              style: TextStyle(
                                fontSize: 13.5,
                                fontWeight: FontWeight.w700,
                                color: c.inkLight,
                              ),
                            ),
                            const SizedBox(height: 5),
                            Text(
                              tr('coachStartHint'),
                              textAlign: TextAlign.center,
                              style: TextStyle(
                                fontSize: 11.5,
                                color: c.inkMuted,
                              ),
                            ),
                          ],
                        ),
                      )
                    else ...[
                      if (thisWeek.isNotEmpty) ...[
                        CozySectionLabel(tr('coachThisWeek')),
                        CozyGroup(children: thisWeek.map(_recordRow).toList()),
                      ],
                      if (earlier.isNotEmpty) ...[
                        CozySectionLabel(tr('coachEarlier')),
                        CozyGroup(children: earlier.map(_recordRow).toList()),
                      ],
                      Padding(
                        padding: const EdgeInsets.only(top: 18),
                        child: Row(
                          mainAxisAlignment: MainAxisAlignment.center,
                          children: [
                            Icon(
                              Icons.lock_outline_rounded,
                              size: 12,
                              color: c.inkMuted,
                            ),
                            const SizedBox(width: 5),
                            Flexible(
                              child: Text(
                                tr('coachHistoryLocalOnly', {
                                  'count': visible.length,
                                }),
                                textAlign: TextAlign.center,
                                style: TextStyle(
                                  fontSize: 11,
                                  height: 1.4,
                                  color: c.inkMuted,
                                ),
                              ),
                            ),
                          ],
                        ),
                      ),
                    ],
                  ],
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }
}
