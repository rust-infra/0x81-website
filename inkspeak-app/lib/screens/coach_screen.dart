import 'package:flutter/material.dart';
import 'package:provider/provider.dart';

import '../core/api.dart';
import '../core/coach_cache.dart';
import '../core/coach_logic.dart';
import '../core/coach_storage.dart';
import '../core/config.dart';
import '../core/context_ext.dart';
import '../core/controllers.dart';
import '../core/i18n.dart';
import '../core/models.dart';
import '../core/page_transitions.dart';
import '../core/theme.dart';
import '../widgets/coach_ui.dart';
import '../widgets/common.dart';
import '../widgets/cozy_ui.dart';
import '../widgets/home_diorama.dart';
import 'coach_editor_screen.dart';
import 'coach_history_screen.dart';
import 'coach_session_screen.dart';
import 'coach_summary_screen.dart';
import 'interview_entry_screen.dart';

const _scenarioOrder = <String, int>{
  'remote_small_talk': 0,
  'ask_for_help': 1,
  'one_on_one': 2,
  'standup_update': 0,
  'code_review': 1,
  'design_discussion': 2,
  'incident_sync': 0,
  'scope_deadline': 1,
};

const _scenarioIcons = <String, IconData>{
  'ask_for_help': Icons.person_outline_rounded,
  'one_on_one': Icons.supervisor_account_outlined,
  'remote_small_talk': Icons.chat_bubble_outline_rounded,
  'standup_update': Icons.campaign_outlined,
  'code_review': Icons.rate_review_outlined,
  'design_discussion': Icons.design_services_outlined,
  'incident_sync': Icons.warning_amber_rounded,
  'scope_deadline': Icons.event_busy_outlined,
};

CozyTone _toneForScenario(String id) {
  switch (id) {
    case 'remote_small_talk':
    case 'code_review':
      return CozyTone.sky;
    case 'ask_for_help':
      return CozyTone.sage;
    case 'one_on_one':
    case 'design_discussion':
      return CozyTone.violet;
    case 'standup_update':
    case 'scope_deadline':
      return CozyTone.amber;
    case 'incident_sync':
      return CozyTone.terra;
    default:
      return CozyTone.neutral;
  }
}

Future<T?> _quiet<T>(Future<T> future) async {
  try {
    return await future;
  } catch (_) {
    return null;
  }
}

class CoachScreen extends StatefulWidget {
  const CoachScreen({super.key});

  @override
  State<CoachScreen> createState() => _CoachScreenState();
}

class _CoachScreenState extends State<CoachScreen> {
  CoachQuotaStatus? _quota;
  List<CoachScenario> _presets = const [];
  List<CoachScenario> _custom = const [];
  List<CoachHistoryRecord> _history = const [];
  bool _loading = true;
  bool _loadError = false;

  @override
  void initState() {
    super.initState();
    _loadWithCache();
  }

  Future<void> _loadWithCache() async {
    final userId = context.read<AuthController>().user?.id;
    final locale = context.localeController.code;
    if (userId != null && userId.isNotEmpty) {
      final cached = await CoachCache.load(
        environment: AppConfig.environment.name,
        userId: userId,
        locale: locale,
      );
      if (cached != null && mounted) {
        setState(() {
          _quota = cached.quota;
          _presets = cached.scenarios;
          _loadError = false;
          _loading = false;
        });
      }
    }
    await _load();
  }

  Future<void> _load() async {
    final api = context.read<InkApi>();
    final lang = context.localeController.code;
    final userId = context.read<AuthController>().user?.id;
    final environment = AppConfig.environment.name;

    // Local scenarios/history come from SharedPreferences and should not wait
    // on the network round-trips.
    final localResults = await Future.wait<Object?>([
      _quiet(CoachStorage.loadCustomScenarios()),
      _quiet(CoachStorage.loadHistory()),
    ]);
    if (!mounted) return;
    setState(() {
      _custom = localResults[0] as List<CoachScenario>? ?? _custom;
      _history = localResults[1] as List<CoachHistoryRecord>? ?? _history;
    });

    final results = await Future.wait<Object?>([
      _quiet(api.getCoachQuota()),
      _quiet(api.listCoachScenarios(lang)),
    ]);
    if (!mounted) return;
    final quota = results[0] as CoachQuotaStatus?;
    final presets = results[1] as List<CoachScenario>?;
    setState(() {
      if (quota != null) _quota = quota;
      if (presets != null) _presets = presets;
      _loadError = quota == null && presets == null && _quota == null;
      _loading = false;
    });
    final mergedQuota = quota ?? _quota;
    final mergedPresets = presets ?? _presets;
    if (userId != null &&
        userId.isNotEmpty &&
        mergedQuota != null &&
        mergedPresets.isNotEmpty) {
      await CoachCache.save(
        environment: environment,
        userId: userId,
        locale: lang,
        quota: mergedQuota,
        scenarios: mergedPresets,
      );
    }
  }

  Future<void> _open(Widget screen) async {
    await Navigator.of(context).push(CozyPageRoute(builder: (_) => screen));
    if (mounted) _load();
  }

  void _start(CoachScenario scenario) {
    final quota = _quota;
    if (quota == null) return;
    if (!canStartCoach(quota).ok) return;
    _open(CoachSessionScreen(scenarioId: scenario.id));
  }

  Future<void> _copyToMine(CoachScenario scenario) async {
    final copy = scenario.copyWith(
      id: 'custom_${DateTime.now().millisecondsSinceEpoch}_${DateTime.now().hashCode.toRadixString(36)}',
      source: 'custom',
      title: '${scenario.title} · ${tr('coachCopySuffix')}',
    );
    await CoachStorage.saveCustomScenario(copy);
    if (!mounted) return;
    await _open(CoachEditorScreen(scenarioId: copy.id));
  }

  String? get _unavailableKind {
    if (_loadError || _quota == null) return 'network';
    final check = canStartCoach(_quota);
    if (!check.ok) return check.reason;
    return null;
  }

  String _resetTime() {
    final resetsAt = _quota?.resetsAt ?? '';
    final parsed = DateTime.tryParse(resetsAt);
    if (parsed == null) return resetsAt;
    final local = parsed.toLocal();
    return '${local.hour.toString().padLeft(2, '0')}:${local.minute.toString().padLeft(2, '0')}';
  }

  String _categoryKey(String category) {
    switch (category) {
      case 'engineering':
        return 'coachCategoryEngineering';
      case 'high_stakes':
        return 'coachCategoryHighStakes';
      default:
        return 'coachCategoryDaily';
    }
  }

  Widget _unavailable(String kind) {
    final c = context.ink;
    final quota = _quota;
    final title = kind == 'quota'
        ? tr('coachQuotaTitle')
        : kind == 'llm'
            ? tr('coachUnavailableLLM')
            : tr('coachLoadFailed');
    final desc = kind == 'quota'
        ? tr('coachQuotaDesc', {
            'limit': quota?.limit ?? 0,
            'time': _resetTime(),
          })
        : kind == 'llm'
            ? tr('coachUnavailableLLMDesc')
            : tr('coachNetworkDesc');
    final tone = kind == 'llm' ? CozyTone.amber : CozyTone.terra;
    final tint = cozyToneColors(c, tone);
    final icon = kind == 'quota'
        ? Icons.hourglass_bottom_rounded
        : kind == 'llm'
            ? Icons.auto_awesome_rounded
            : Icons.cloud_off_rounded;
    return ListView(
      padding: const EdgeInsets.fromLTRB(18, 28, 18, 140),
      children: [
        Container(
          padding: const EdgeInsets.all(20),
          decoration: BoxDecoration(
            color: c.card,
            borderRadius: BorderRadius.circular(24),
            border: Border.all(color: c.cardBorder),
            boxShadow: [
              BoxShadow(
                color: c.shadow.withOpacity(c.shadowOpacity * 0.5),
                blurRadius: 18,
                offset: const Offset(0, 8),
              ),
            ],
          ),
          child: Column(
            children: [
              Container(
                width: 64,
                height: 64,
                alignment: Alignment.center,
                decoration: BoxDecoration(
                  color: tint.bg,
                  shape: BoxShape.circle,
                ),
                child: Icon(icon, color: tint.stamp, size: 28),
              ),
              const SizedBox(height: 16),
              Text(
                title,
                textAlign: TextAlign.center,
                style: serifText(
                  fontSize: 19,
                  fontWeight: FontWeight.w800,
                  color: c.ink,
                ),
              ),
              const SizedBox(height: 8),
              Text(
                desc,
                textAlign: TextAlign.center,
                style: TextStyle(
                  fontSize: 12.5,
                  height: 1.55,
                  color: c.inkLight,
                ),
              ),
              const SizedBox(height: 20),
              if (kind != 'llm') ...[
                CozyPrimaryButton(
                  label: tr('coachRetry'),
                  onTap: () {
                    setState(() => _loading = true);
                    _load();
                  },
                ),
                const SizedBox(height: 9),
              ],
              CozySecondaryButton(
                label: tr('coachViewHistory'),
                onTap: () => _open(const CoachHistoryScreen()),
              ),
            ],
          ),
        ),
      ],
    );
  }

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final quota = _quota;
    final unavailable = _unavailableKind;
    final groups = groupScenarios(
      _presets
          .where((scenario) => !scenario.id.startsWith('interview_'))
          .toList(),
    );
    final quotaUnlimited = quota != null &&
        (!quota.enabled || quota.limit == 0 || quota.remaining == null);

    return Stack(
      children: [
        const Positioned.fill(child: HomeBackdrop()),
        SafeArea(
          bottom: false,
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Padding(
                padding: const EdgeInsets.fromLTRB(16, 4, 16, 8),
                child: Row(
                  children: [
                    const BrandMark(),
                    const SizedBox(width: 10),
                    Expanded(
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Text(
                            tr('coachPageTitle'),
                            style: serifText(
                              fontSize: 22,
                              fontWeight: FontWeight.w800,
                              color: c.ink,
                              height: 1.05,
                              letterSpacing: 0.1,
                            ),
                          ),
                          const SizedBox(height: 2),
                          Text(
                            tr('homeCoachDesc'),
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
                    if (quota == null)
                      const QuotaPill(label: '—', icon: null)
                    else if (quotaUnlimited)
                      QuotaPill(
                        label: tr('coachUnlimited'),
                        icon: Icons.auto_awesome_rounded,
                      )
                    else
                      QuotaPill(
                        label: tr('coachToday'),
                        value: quota.remaining ?? 0,
                        limit: quota.limit,
                        icon: Icons.auto_awesome_rounded,
                      ),
                  ],
                ),
              ),
              Expanded(
                child: CozySwitcher(
                  duration: const Duration(milliseconds: 300),
                  fit: StackFit.expand,
                  child: _loading
                      ? const LoadingView(key: ValueKey('coach-loading'))
                      : unavailable != null
                          ? KeyedSubtree(
                              key: ValueKey('coach-$unavailable'),
                              child: _unavailable(unavailable),
                            )
                          : ListView(
                              key: const ValueKey('coach-list'),
                              padding:
                                  const EdgeInsets.fromLTRB(16, 6, 16, 150),
                              children: [
                                _InterviewHeroCard(
                                  onTap: () =>
                                      _open(const InterviewEntryScreen()),
                                ),
                                for (final group in groups) ...[
                                  CozySectionLabel(
                                    tr(_categoryKey(group.category)),
                                  ),
                                  CozyGroup(
                                    children: [
                                      for (final scenario
                                          in (group.items.toList()
                                            ..sort(
                                              (a, b) =>
                                                  (_scenarioOrder[a.id] ??
                                                      999) -
                                                  (_scenarioOrder[b.id] ?? 999),
                                            )))
                                        CozyRow(
                                          icon: _scenarioIcons[scenario.id] ??
                                              Icons.forum_outlined,
                                          tone: _toneForScenario(scenario.id),
                                          title: scenario.title,
                                          subtitle: scenario.description,
                                          meta:
                                              '${scenario.persona.locale} · ${tr('coachTurns', {
                                                'count': scenario.maxTurns
                                              })}',
                                          badge: scenario.id == 'standup_update'
                                              ? tr('coachRecommended')
                                              : null,
                                          badgeTone: CozyTone.sage,
                                          onTap: () => _start(scenario),
                                          onLongPress: () =>
                                              _copyToMine(scenario),
                                          right: RowIconButton(
                                            icon: Icons.copy_rounded,
                                            label: tr('coachCopyScenario'),
                                            onTap: () => _copyToMine(scenario),
                                          ),
                                        ),
                                    ],
                                  ),
                                ],
                                CozySectionLabel(tr('coachMyScenarios')),
                                if (_custom.isNotEmpty)
                                  CozyGroup(
                                    children: [
                                      for (final scenario in _custom)
                                        CozyRow(
                                          icon: Icons.auto_awesome_rounded,
                                          tone: CozyTone.violet,
                                          title: scenario.title,
                                          subtitle: scenario.description,
                                          meta:
                                              '${scenario.persona.locale} · ${tr('coachTurns', {
                                                'count': scenario.maxTurns
                                              })}',
                                          onTap: unavailable == null
                                              ? () => _start(scenario)
                                              : null,
                                          onLongPress: () => _open(
                                            CoachEditorScreen(
                                              scenarioId: scenario.id,
                                            ),
                                          ),
                                          right: RowIconButton(
                                            icon: Icons.edit_rounded,
                                            label: tr('coachEdit'),
                                            onTap: () => _open(
                                              CoachEditorScreen(
                                                scenarioId: scenario.id,
                                              ),
                                            ),
                                          ),
                                        ),
                                    ],
                                  ),
                                CozyDashedAction(
                                  label: tr('coachNewScenario'),
                                  icon: Icons.add_rounded,
                                  onTap: () => _open(const CoachEditorScreen()),
                                ),
                                if (_custom.isEmpty)
                                  Padding(
                                    padding:
                                        const EdgeInsets.fromLTRB(4, 8, 4, 0),
                                    child: Text(
                                      tr('coachNoCustomScenarios'),
                                      style: TextStyle(
                                        fontSize: 11.5,
                                        height: 1.45,
                                        color: c.inkMuted,
                                      ),
                                    ),
                                  ),
                                CozySectionLabel(
                                  tr('coachRecentPractice'),
                                  action: CozyTextAction(
                                    label: tr('coachHistoryTitle'),
                                    onTap: () =>
                                        _open(const CoachHistoryScreen()),
                                  ),
                                ),
                                if (_history.isEmpty)
                                  Container(
                                    padding: const EdgeInsets.symmetric(
                                      vertical: 24,
                                      horizontal: 16,
                                    ),
                                    decoration: BoxDecoration(
                                      color: c.card,
                                      borderRadius: BorderRadius.circular(20),
                                      border: Border.all(color: c.cardBorder),
                                    ),
                                    child: Column(
                                      children: [
                                        Icon(
                                          Icons.history_rounded,
                                          size: 24,
                                          color: c.inkMuted,
                                        ),
                                        const SizedBox(height: 8),
                                        Text(
                                          tr('coachNoHistory'),
                                          style: TextStyle(
                                            fontSize: 13,
                                            color: c.inkLight,
                                          ),
                                        ),
                                        const SizedBox(height: 4),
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
                                else
                                  CozyGroup(
                                    children: [
                                      for (final record in _history.take(4))
                                        CozyRow(
                                          icon: Icons.history_rounded,
                                          tone: record.scenarioId
                                                  .startsWith('interview_')
                                              ? CozyTone.terra
                                              : CozyTone.sky,
                                          title: resolveScenarioTitle(
                                            record.scenarioId,
                                            record.scenarioTitle,
                                            [..._presets, ..._custom],
                                          ),
                                          meta: '${tr('coachTurns', {
                                                'count':
                                                    record.summary.stats.turns
                                              })} · ${record.summary.stats.corrections} ${tr('coachCorrectionsInline')}',
                                          onTap: () => _open(
                                            CoachSummaryScreen(record: record),
                                          ),
                                        ),
                                    ],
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

class _InterviewHeroCard extends StatelessWidget {
  const _InterviewHeroCard({required this.onTap});

  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    return CozyPressable(
      onTap: onTap,
      scaleTo: 0.985,
      semanticLabel: tr('coachInterviewTitle'),
      child: Container(
        clipBehavior: Clip.antiAlias,
        padding: const EdgeInsets.fromLTRB(14, 14, 12, 14),
        decoration: BoxDecoration(
          color: c.mode1Bg,
          borderRadius: BorderRadius.circular(24),
          border: Border.all(color: c.cardBorder),
          boxShadow: [
            BoxShadow(
              color: c.shadow.withOpacity(c.shadowOpacity * 0.5),
              blurRadius: 16,
              offset: const Offset(0, 8),
            ),
          ],
        ),
        child: Row(
          children: [
            Container(
              width: 46,
              height: 46,
              alignment: Alignment.center,
              decoration: BoxDecoration(
                color: c.accentSoft,
                borderRadius: BorderRadius.circular(16),
              ),
              child: Icon(
                Icons.record_voice_over_rounded,
                color: c.accentDeep,
                size: 22,
              ),
            ),
            const SizedBox(width: 12),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    tr('coachInterviewTitle'),
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(
                      fontSize: 15,
                      height: 1.35,
                      fontWeight: FontWeight.w800,
                      color: c.ink,
                    ),
                  ),
                  const SizedBox(height: 3),
                  Text(
                    tr('coachInterviewIntro'),
                    maxLines: 2,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(
                      fontSize: 11.5,
                      height: 1.45,
                      fontWeight: FontWeight.w500,
                      color: c.inkLight,
                    ),
                  ),
                  const SizedBox(height: 6),
                  Row(
                    children: [
                      Icon(
                        Icons.info_outline_rounded,
                        size: 12,
                        color: c.amberDeep,
                      ),
                      const SizedBox(width: 4),
                      Expanded(
                        child: Text(
                          tr('coachReminder'),
                          maxLines: 2,
                          overflow: TextOverflow.ellipsis,
                          style: TextStyle(
                            fontSize: 10,
                            height: 1.35,
                            fontWeight: FontWeight.w600,
                            color: c.inkMuted,
                          ),
                        ),
                      ),
                    ],
                  ),
                ],
              ),
            ),
            const SizedBox(width: 8),
            Container(
              width: 32,
              height: 32,
              alignment: Alignment.center,
              decoration: BoxDecoration(
                color: c.card,
                shape: BoxShape.circle,
                border: Border.all(color: c.cardBorder),
              ),
              child: Icon(
                Icons.arrow_forward_rounded,
                size: 16,
                color: c.accentDeep,
              ),
            ),
          ],
        ),
      ),
    );
  }
}
