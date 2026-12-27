import 'package:flutter/material.dart';
import 'package:provider/provider.dart';

import '../core/api.dart';
import '../core/coach_logic.dart';
import '../core/coach_storage.dart';
import '../core/context_ext.dart';
import '../core/format.dart';
import '../core/i18n.dart';
import '../core/models.dart';
import '../core/page_transitions.dart';
import '../core/speech_service.dart';
import '../core/theme.dart';
import '../widgets/coach_ui.dart';
import '../widgets/cozy_ui.dart';
import 'coach_session_screen.dart';

class CoachSummaryScreen extends StatefulWidget {
  const CoachSummaryScreen({
    super.key,
    this.record,
    this.scenario,
    this.history,
    this.startedAt,
    this.interview,
  });

  final CoachHistoryRecord? record;
  final CoachScenario? scenario;
  final List<CoachSessionTurn>? history;
  final int? startedAt;
  final InterviewContext? interview;

  @override
  State<CoachSummaryScreen> createState() => _CoachSummaryScreenState();
}

class _CoachSummaryScreenState extends State<CoachSummaryScreen> {
  CoachSummaryResponse? _summary;
  CoachScenario? _scenario;
  int _durationSeconds = 0;
  bool _loading = true;
  bool _failed = false;
  bool _saved = false;
  String _coachVoice = 'global';

  @override
  void initState() {
    super.initState();
    _scenario = widget.scenario;
    CoachStorage.loadPrefs().then((prefs) {
      if (mounted) setState(() => _coachVoice = prefs.coachVoice);
    });
    if (widget.record != null) {
      _summary = widget.record!.summary;
      _durationSeconds = widget.record!.durationSeconds;
      _saved = true;
      _loading = false;
    } else {
      _loadSummary();
    }
  }

  Future<void> _loadSummary() async {
    final scenario = widget.scenario;
    final history = widget.history;
    if (scenario == null || history == null || history.isEmpty) {
      setState(() {
        _failed = true;
        _loading = false;
      });
      return;
    }
    setState(() {
      _loading = true;
      _failed = false;
    });
    try {
      final result = await context.read<InkApi>().postCoachSummary(
            scenario: scenario,
            history: wireHistory(history),
            locale: context.localeController.code,
            interview: widget.interview,
          );
      if (!mounted) return;
      final startedAt =
          widget.startedAt ?? DateTime.now().millisecondsSinceEpoch;
      final duration =
          ((DateTime.now().millisecondsSinceEpoch - startedAt) / 1000)
              .round()
              .clamp(1, 86400)
              .toInt();
      setState(() {
        _summary = result;
        _durationSeconds = duration;
        _loading = false;
      });
    } catch (_) {
      if (!mounted) return;
      setState(() {
        _failed = true;
        _loading = false;
      });
    }
  }

  Future<void> _save() async {
    final summary = _summary;
    if (summary == null || _saved) return;
    final scenario = _scenario;
    final startedAt = widget.startedAt ?? DateTime.now().millisecondsSinceEpoch;
    final record = summaryRecordFromSession(
      scenarioId: scenario?.id ?? widget.record?.scenarioId ?? 'unknown',
      scenarioTitle: scenario?.title ?? widget.record?.scenarioTitle ?? '',
      durationSeconds: _durationSeconds.clamp(1, 86400).toInt(),
      startedAt: startedAt,
      summary: summary,
    );
    await CoachStorage.saveHistory(record);
    if (!mounted) return;
    setState(() => _saved = true);
  }

  Future<void> _play(String text) async {
    final locale = _scenario?.persona.locale ?? 'en-US';
    await SpeechService.instance.speak(
      text,
      language: locale,
      scenarioGender: _coachVoice == 'global' ? null : _coachVoice,
    );
  }

  Widget _panel(String title, List<Widget> children) {
    final c = context.ink;
    return Container(
      margin: const EdgeInsets.only(top: 12),
      padding: const EdgeInsets.all(15),
      decoration: BoxDecoration(
        color: c.card,
        borderRadius: BorderRadius.circular(20),
        border: Border.all(color: c.cardBorder),
        boxShadow: [
          BoxShadow(
            color: c.shadow.withOpacity(c.shadowOpacity * 0.35),
            blurRadius: 12,
            offset: const Offset(0, 5),
          ),
        ],
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            title,
            style: TextStyle(
              fontSize: 11,
              fontWeight: FontWeight.w800,
              letterSpacing: 0.6,
              color: c.inkMuted,
            ),
          ),
          const SizedBox(height: 10),
          ...children,
        ],
      ),
    );
  }

  Widget _bullet(IconData icon, String text, CozyTone tone) {
    final c = context.ink;
    final tint = cozyToneColors(c, tone);
    return Padding(
      padding: const EdgeInsets.only(top: 8),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Container(
            width: 21,
            height: 21,
            margin: const EdgeInsets.only(top: 1),
            alignment: Alignment.center,
            decoration: BoxDecoration(
              color: tint.bg,
              shape: BoxShape.circle,
            ),
            child: Icon(icon, size: 13, color: tint.stamp),
          ),
          const SizedBox(width: 9),
          Expanded(
            child: Text(
              text,
              style: TextStyle(
                fontSize: 13,
                height: 1.55,
                color: c.ink,
              ),
            ),
          ),
        ],
      ),
    );
  }

  Widget _errorState(BuildContext context) {
    final c = context.ink;
    final scenario = _scenario;
    return Center(
      child: SingleChildScrollView(
        padding: const EdgeInsets.fromLTRB(26, 30, 26, 56),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Container(
              width: 72,
              height: 72,
              alignment: Alignment.center,
              decoration: BoxDecoration(
                color: c.card,
                borderRadius: BorderRadius.circular(22),
                border: Border.all(color: c.cardBorder),
                boxShadow: [
                  BoxShadow(
                    color: c.shadow.withOpacity(c.shadowOpacity * 0.35),
                    blurRadius: 12,
                    offset: const Offset(0, 5),
                  ),
                ],
              ),
              child: Icon(
                Icons.error_outline_rounded,
                color: c.accentDeep,
                size: 30,
              ),
            ),
            if (scenario?.title.isNotEmpty == true) ...[
              const SizedBox(height: 14),
              Text(
                scenario!.title,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(fontSize: 12, color: c.inkMuted),
              ),
            ],
            const SizedBox(height: 8),
            Text(
              tr('coachSummaryFailedTitle'),
              textAlign: TextAlign.center,
              style: serifText(
                fontSize: 18,
                fontWeight: FontWeight.w800,
                color: c.ink,
              ),
            ),
            const SizedBox(height: 8),
            Text(
              tr('coachSummaryFailedDesc'),
              textAlign: TextAlign.center,
              style: TextStyle(
                fontSize: 12,
                height: 1.55,
                color: c.inkMuted,
              ),
            ),
            const SizedBox(height: 20),
            CozyPrimaryButton(
              label: tr('coachSummaryRetry'),
              onTap: _loadSummary,
            ),
            const SizedBox(height: 9),
            CozySecondaryButton(
              label: tr('coachBackToHome'),
              onTap: () =>
                  Navigator.of(context).popUntil((route) => route.isFirst),
            ),
          ],
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final summary = _summary;
    final scenario = _scenario;
    final isInterview = summary?.interviewFeedback != null ||
        widget.interview != null ||
        (widget.record?.scenarioId.startsWith('interview_') ?? false);
    final title = scenario?.title ?? widget.record?.scenarioTitle ?? '';
    final scenarioId = scenario?.id ?? widget.record?.scenarioId ?? 'coach';
    final sceneLabel = scenarioId.replaceAll('_', ' ').toUpperCase();
    final duration = formatDurationSeconds(_durationSeconds);

    return Scaffold(
      backgroundColor: c.paper,
      body: SafeArea(
        child: Column(
          children: [
            CozyHeader(
              title: isInterview
                  ? tr('coachInterviewDebrief')
                  : tr('coachSessionSummary'),
              onBack: () => Navigator.of(context).maybePop(),
              right: _saved && !_loading && !_failed
                  ? CozyBadge(
                      label: tr('coachAutoSavedBadge'),
                      tone: CozyTone.sage,
                      icon: Icons.check_rounded,
                    )
                  : null,
            ),
            Expanded(
              child: CozySwitcher(
                duration: const Duration(milliseconds: 320),
                offset: const Offset(0, 0.025),
                fit: StackFit.expand,
                child: _loading
                    ? Center(
                        key: const ValueKey('summary-loading'),
                        child: Column(
                          mainAxisSize: MainAxisSize.min,
                          children: [
                            CircularProgressIndicator(
                              color: c.accent,
                              strokeWidth: 2.5,
                            ),
                            const SizedBox(height: 12),
                            Text(
                              tr('coachSummaryLoading'),
                              style: TextStyle(color: c.inkMuted),
                            ),
                          ],
                        ),
                      )
                    : _failed || summary == null
                        ? KeyedSubtree(
                            key: const ValueKey('summary-error'),
                            child: _errorState(context),
                          )
                        : ListView(
                            key: const ValueKey('summary-content'),
                            padding: const EdgeInsets.fromLTRB(16, 0, 16, 40),
                            children: [
                              Container(
                                padding: const EdgeInsets.all(16),
                                decoration: BoxDecoration(
                                  color: c.card,
                                  borderRadius: BorderRadius.circular(24),
                                  border: Border.all(color: c.cardBorder),
                                  boxShadow: [
                                    BoxShadow(
                                      color: c.shadow
                                          .withOpacity(c.shadowOpacity * 0.5),
                                      blurRadius: 18,
                                      offset: const Offset(0, 8),
                                    ),
                                  ],
                                ),
                                child: Column(
                                  children: [
                                    Text(
                                      sceneLabel,
                                      textAlign: TextAlign.center,
                                      style: TextStyle(
                                        fontSize: 10.5,
                                        letterSpacing: 1.2,
                                        fontWeight: FontWeight.w700,
                                        color: c.inkMuted,
                                      ),
                                    ),
                                    const SizedBox(height: 6),
                                    Text(
                                      title,
                                      textAlign: TextAlign.center,
                                      style: serifText(
                                        fontSize: 20,
                                        fontWeight: FontWeight.w800,
                                        color: c.ink,
                                      ),
                                    ),
                                    const SizedBox(height: 14),
                                    Row(
                                      children: [
                                        Expanded(
                                          child: CozyStatTile(
                                            value: '${summary.stats.turns}',
                                            label: tr('coachRounds'),
                                          ),
                                        ),
                                        const SizedBox(width: 7),
                                        Expanded(
                                          child: CozyStatTile(
                                            value:
                                                '${summary.stats.corrections}',
                                            label: tr('coachCorrections'),
                                          ),
                                        ),
                                        const SizedBox(width: 7),
                                        Expanded(
                                          child: CozyStatTile(
                                            value: duration,
                                            label: tr('coachDuration'),
                                          ),
                                        ),
                                      ],
                                    ),
                                  ],
                                ),
                              ),
                              _panel(tr('coachOverall'), [
                                Text(
                                  summary.overallZh,
                                  style: TextStyle(
                                    fontSize: 13.5,
                                    height: 1.62,
                                    color: c.ink,
                                  ),
                                ),
                                if (summary.overallEn.isNotEmpty)
                                  Padding(
                                    padding: const EdgeInsets.only(top: 8),
                                    child: Text(
                                      summary.overallEn,
                                      style: TextStyle(
                                        fontSize: 12.5,
                                        height: 1.6,
                                        color: c.inkMuted,
                                      ),
                                    ),
                                  ),
                              ]),
                              if (summary.strengths.isNotEmpty)
                                _panel(tr('coachHighlights'), [
                                  for (final item in summary.strengths)
                                    _bullet(
                                      Icons.check_rounded,
                                      item,
                                      CozyTone.sage,
                                    ),
                                ]),
                              if (summary.improvements.isNotEmpty)
                                _panel(tr('coachImprovements'), [
                                  for (final item in summary.improvements)
                                    _bullet(
                                      Icons.arrow_forward_rounded,
                                      item,
                                      CozyTone.amber,
                                    ),
                                ]),
                              if (summary.interviewFeedback != null)
                                _panel(tr('coachInterviewFeedback'), [
                                  Text(
                                    summary.interviewFeedback!.starStructure,
                                    style: TextStyle(
                                      fontSize: 13,
                                      height: 1.58,
                                      color: c.ink,
                                    ),
                                  ),
                                  Padding(
                                    padding: const EdgeInsets.only(top: 8),
                                    child: Text(
                                      summary
                                          .interviewFeedback!.quantifiedImpact,
                                      style: TextStyle(
                                        fontSize: 13,
                                        height: 1.58,
                                        color: c.ink,
                                      ),
                                    ),
                                  ),
                                  for (final spot
                                      in summary.interviewFeedback!.weakSpots)
                                    _bullet(
                                      Icons.arrow_forward_rounded,
                                      spot,
                                      CozyTone.terra,
                                    ),
                                ]),
                              if (summary.expressions.isNotEmpty)
                                _panel(
                                  isInterview
                                      ? tr('coachPhrasesToAdd')
                                      : tr('coachExpressions'),
                                  [
                                    for (final expression
                                        in summary.expressions)
                                      Container(
                                        margin: const EdgeInsets.only(top: 8),
                                        padding: const EdgeInsets.all(11),
                                        decoration: BoxDecoration(
                                          color: c.cardAlt,
                                          borderRadius:
                                              BorderRadius.circular(14),
                                          border:
                                              Border.all(color: c.cardBorder),
                                        ),
                                        child: Row(
                                          children: [
                                            Expanded(
                                              child: Column(
                                                crossAxisAlignment:
                                                    CrossAxisAlignment.start,
                                                children: [
                                                  Text(
                                                    expression.en,
                                                    style: TextStyle(
                                                      fontSize: 13,
                                                      height: 1.4,
                                                      fontWeight:
                                                          FontWeight.w700,
                                                      color: c.ink,
                                                    ),
                                                  ),
                                                  if (expression.zh.isNotEmpty)
                                                    Padding(
                                                      padding:
                                                          const EdgeInsets.only(
                                                        top: 2,
                                                      ),
                                                      child: Text(
                                                        expression.zh,
                                                        style: TextStyle(
                                                          fontSize: 11.5,
                                                          height: 1.4,
                                                          color: c.inkMuted,
                                                        ),
                                                      ),
                                                    ),
                                                ],
                                              ),
                                            ),
                                            const SizedBox(width: 8),
                                            CozyPressable(
                                              onTap: () => _play(expression.en),
                                              scaleTo: 0.92,
                                              semanticLabel:
                                                  '${tr('coachReplay')}: ${expression.en}',
                                              child: Container(
                                                padding:
                                                    const EdgeInsets.symmetric(
                                                  horizontal: 9,
                                                  vertical: 5,
                                                ),
                                                decoration: BoxDecoration(
                                                  color: c.card,
                                                  borderRadius:
                                                      BorderRadius.circular(
                                                          999),
                                                  border: Border.all(
                                                    color: c.line,
                                                  ),
                                                ),
                                                child: Row(
                                                  mainAxisSize:
                                                      MainAxisSize.min,
                                                  children: [
                                                    Icon(
                                                      Icons.volume_up_outlined,
                                                      size: 13,
                                                      color: c.inkLight,
                                                    ),
                                                    const SizedBox(width: 3),
                                                    Text(
                                                      tr('coachReplay'),
                                                      style: TextStyle(
                                                        fontSize: 10,
                                                        fontWeight:
                                                            FontWeight.w800,
                                                        color: c.inkLight,
                                                      ),
                                                    ),
                                                  ],
                                                ),
                                              ),
                                            ),
                                          ],
                                        ),
                                      ),
                                  ],
                                ),
                              const SizedBox(height: 18),
                              if (scenario != null) ...[
                                CozyPrimaryButton(
                                  label: tr('coachTryAgain'),
                                  icon: Icons.refresh_rounded,
                                  onTap: () {
                                    Navigator.of(context).pushReplacement(
                                      CozyPageRoute(
                                        builder: (_) => CoachSessionScreen(
                                          scenarioId: scenario.id,
                                          interviewKind: widget.interview?.kind,
                                          interviewProfile:
                                              widget.interview?.profile,
                                        ),
                                      ),
                                    );
                                  },
                                ),
                                const SizedBox(height: 9),
                              ],
                              CozySecondaryButton(
                                label: tr('coachChangeScenario'),
                                onTap: () => Navigator.of(context)
                                    .popUntil((route) => route.isFirst),
                              ),
                              const SizedBox(height: 10),
                              Center(
                                child: _saved
                                    ? CozyBadge(
                                        label: tr('coachHistorySaved'),
                                        tone: CozyTone.sage,
                                        icon: Icons.check_rounded,
                                      )
                                    : CozyTextAction(
                                        label: tr('coachSaveHistory'),
                                        icon: Icons.bookmark_add_outlined,
                                        onTap: _save,
                                      ),
                              ),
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
