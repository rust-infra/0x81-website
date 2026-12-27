import 'package:flutter/material.dart';
import 'package:provider/provider.dart';

import '../core/api.dart';
import '../core/context_ext.dart';
import '../core/i18n.dart';
import '../core/models.dart';
import '../core/page_transitions.dart';
import '../core/speech_service.dart';
import '../core/srs.dart';
import '../core/storage.dart';
import '../core/theme.dart';
import '../widgets/common.dart';
import '../widgets/cozy_ui.dart';
import '../widgets/home_diorama.dart';

const _speakKey = 'study_speak';
const _modeKey = 'study_mode';

class StudyScreen extends StatefulWidget {
  const StudyScreen({super.key, required this.deckId});

  final String deckId;

  @override
  State<StudyScreen> createState() => _StudyScreenState();
}

class _StudyScreenState extends State<StudyScreen> {
  List<StudyCard> _queue = const [];
  int _index = 0;
  bool _showAnswer = false;
  bool _loading = true;
  bool _transitioning = false;
  bool _speakEnabled = true;
  String _studyMode = 'en-zh';
  final Map<String, int> _sessionStats = {
    'again': 0,
    'hard': 0,
    'good': 0,
    'easy': 0,
  };
  DateTime _cardStartedAt = DateTime.now();

  @override
  void initState() {
    super.initState();
    _loadPrefs();
    _load();
  }

  @override
  void dispose() {
    SpeechService.instance.stopSpeaking();
    super.dispose();
  }

  Future<void> _loadPrefs() async {
    final speak = await AppStorage.getString(_speakKey);
    final mode = await AppStorage.getString(_modeKey);
    if (!mounted) return;
    setState(() {
      _speakEnabled = speak != '0';
      if (mode == 'zh-en' || mode == 'en-zh') _studyMode = mode!;
    });
  }

  Future<void> _load() async {
    setState(() {
      _loading = true;
      _showAnswer = false;
    });
    try {
      final cards = await context.read<InkApi>().listStudyCards(widget.deckId);
      final now = DateTime.now();
      final due = cards.where((sc) {
        final progress = sc.progress;
        if (progress == null) return true;
        final dueDate = DateTime.tryParse(progress.dueDate);
        return dueDate == null || !dueDate.isAfter(now);
      }).toList();
      due.sort((a, b) {
        final aDue =
            a.progress == null ? null : DateTime.tryParse(a.progress!.dueDate);
        final bDue =
            b.progress == null ? null : DateTime.tryParse(b.progress!.dueDate);
        if (aDue != null && bDue != null) return aDue.compareTo(bDue);
        if (aDue == null && bDue == null) {
          return a.card.createdAt.compareTo(b.card.createdAt);
        }
        return aDue == null ? 1 : -1;
      });
      if (!mounted) return;
      setState(() {
        _queue = due;
        _index = 0;
        _loading = false;
        _sessionStats.updateAll((_, __) => 0);
      });
      _startCard();
    } catch (_) {
      if (!mounted) return;
      setState(() {
        _queue = const [];
        _loading = false;
      });
    }
  }

  StudyCard? get _current =>
      _index >= 0 && _index < _queue.length ? _queue[_index] : null;

  void _speakCurrent() {
    final current = _current;
    if (!_speakEnabled || current == null) return;
    if (_studyMode == 'en-zh') {
      SpeechService.instance.speak(current.card.front, language: 'en-US');
    } else {
      SpeechService.instance.speak(current.card.back, language: 'zh-CN');
    }
  }

  void _startCard() {
    _cardStartedAt = DateTime.now();
    if (_current != null && !_showAnswer) _speakCurrent();
  }

  void _flip() {
    if (_showAnswer || _transitioning || _current == null) return;
    setState(() => _showAnswer = true);
    final example = _current!.card.examples.isNotEmpty
        ? _current!.card.examples.first
        : null;
    if (_speakEnabled && example != null) {
      SpeechService.instance.speak(example.sentenceEn, language: 'en-US');
    }
  }

  Future<void> _toggleSpeak() async {
    final next = !_speakEnabled;
    setState(() => _speakEnabled = next);
    await AppStorage.setString(_speakKey, next ? '1' : '0');
    if (!next) {
      await SpeechService.instance.stopSpeaking();
    } else {
      _speakCurrent();
    }
  }

  Future<void> _toggleMode() async {
    final next = _studyMode == 'en-zh' ? 'zh-en' : 'en-zh';
    setState(() => _studyMode = next);
    await AppStorage.setString(_modeKey, next);
    await SpeechService.instance.stopSpeaking();
  }

  Future<void> _rate(String rating) async {
    final current = _current;
    if (current == null || _transitioning) return;
    setState(() => _transitioning = true);
    final elapsedMs = DateTime.now().difference(_cardStartedAt).inMilliseconds;
    final updated = calculateSrs(progressToSrs(current.progress), rating);
    final api = context.read<InkApi>();
    try {
      await SpeechService.instance.stopSpeaking();
      await api.upsertCardProgress(
        current.card.id,
        srsStatus: updated.status,
        interval: updated.interval,
        repetitions: updated.repetitions,
        easeFactor: updated.easeFactor,
        dueDate: updated.dueDate.toIso8601String(),
        lastReviewedAt: DateTime.now().toIso8601String(),
      );
      await api.createReviewLog(
        cardId: current.card.id,
        deckId: current.card.deckId,
        rating: rating,
        timeMs: elapsedMs,
      );
    } catch (_) {
      // Do not interrupt study on transient sync failures.
    }
    if (!mounted) return;
    setState(() {
      _sessionStats[rating] = (_sessionStats[rating] ?? 0) + 1;
      _index += 1;
      _showAnswer = false;
      _transitioning = false;
    });
    _startCard();
  }

  String _ratingLabel(String rating) {
    switch (rating) {
      case 'again':
        return tr('again');
      case 'hard':
        return tr('hard');
      case 'good':
        return tr('good');
      default:
        return tr('easy');
    }
  }

  Widget _frontView() {
    final c = context.ink;
    final current = _current!;
    final text = _studyMode == 'en-zh' ? current.card.front : current.card.back;
    return Column(
      mainAxisSize: MainAxisSize.min,
      children: [
        Text(
          text,
          textAlign: TextAlign.center,
          style: TextStyle(
            fontSize: 30,
            fontWeight: FontWeight.w700,
            color: c.studyText,
          ),
        ),
        if (current.card.pronunciation != null &&
            current.card.pronunciation!.isNotEmpty)
          Padding(
            padding: const EdgeInsets.only(top: 10),
            child: Text(
              current.card.pronunciation!,
              style: TextStyle(fontSize: 16, color: c.studyMuted),
            ),
          ),
        Padding(
          padding: const EdgeInsets.only(top: 28),
          child: Text(
            tr('flipHint'),
            style: TextStyle(fontSize: 12, color: c.studyMuted),
          ),
        ),
      ],
    );
  }

  Widget _backView() {
    final c = context.ink;
    final current = _current!;
    final text = _studyMode == 'en-zh' ? current.card.back : current.card.front;
    final example =
        current.card.examples.isNotEmpty ? current.card.examples.first : null;
    return Column(
      mainAxisSize: MainAxisSize.min,
      children: [
        Text(
          text,
          textAlign: TextAlign.center,
          style: TextStyle(
            fontSize: 22,
            height: 32 / 22,
            color: c.studyText,
          ),
        ),
        if (example != null)
          Padding(
            padding: const EdgeInsets.only(top: 18),
            child: Column(
              children: [
                Text(
                  example.sentenceEn,
                  textAlign: TextAlign.center,
                  style: TextStyle(
                    fontSize: 14,
                    fontStyle: FontStyle.italic,
                    color: c.studyMuted,
                  ),
                ),
                if (example.translationZh.isNotEmpty)
                  Padding(
                    padding: const EdgeInsets.only(top: 6),
                    child: Text(
                      example.translationZh,
                      textAlign: TextAlign.center,
                      style: TextStyle(fontSize: 13, color: c.studyMuted),
                    ),
                  ),
              ],
            ),
          ),
        const SizedBox(height: 24),
        Wrap(
          spacing: 10,
          runSpacing: 10,
          alignment: WrapAlignment.center,
          children: ['again', 'hard', 'good', 'easy'].map((rating) {
            final palette = <String, (Color, Color)>{
              'again': (c.accentSoft, c.accentDeep),
              'hard': (c.amberSoft, c.amberDeep),
              'good': (c.sageSoft, c.sageDeep),
              'easy': (c.skySoft, c.skyDeep),
            };
            final pair = palette[rating] ?? (c.accentSoft, c.accentDeep);
            return Opacity(
              opacity: _transitioning ? 0.5 : 1,
              child: CozyPressable(
                onTap: _transitioning ? null : () => _rate(rating),
                scaleTo: 0.95,
                child: Container(
                  padding: const EdgeInsets.symmetric(
                    horizontal: 18,
                    vertical: 10,
                  ),
                  decoration: BoxDecoration(
                    color: pair.$1,
                    borderRadius: BorderRadius.circular(999),
                    border: Border.all(color: pair.$2.withOpacity(0.25)),
                  ),
                  child: Text(
                    _ratingLabel(rating),
                    style: TextStyle(
                      color: pair.$2,
                      fontSize: 13,
                      fontWeight: FontWeight.w800,
                    ),
                  ),
                ),
              ),
            );
          }).toList(),
        ),
      ],
    );
  }

  Widget _doneView() {
    final c = context.ink;
    final total =
        _sessionStats.values.fold<int>(0, (sum, value) => sum + value);
    final remembered =
        (_sessionStats['good'] ?? 0) + (_sessionStats['easy'] ?? 0);
    final again = (_sessionStats['again'] ?? 0) + (_sessionStats['hard'] ?? 0);
    final accuracy = total > 0 ? (remembered / total * 100).round() : 0;
    return SingleChildScrollView(
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          Text(
            tr('doneTitle'),
            style: serifText(
              fontSize: 22,
              fontWeight: FontWeight.w700,
              color: c.studyText,
            ),
          ),
          const SizedBox(height: 8),
          Text(
            tr('doneMeta', {'count': total}),
            style: TextStyle(fontSize: 13, color: c.studyMuted),
          ),
          const SizedBox(height: 22),
          Container(
            width: double.infinity,
            padding: const EdgeInsets.all(20),
            decoration: BoxDecoration(
              color: c.card,
              borderRadius: BorderRadius.circular(20),
              border: Border.all(color: c.cardBorder),
              boxShadow: [
                BoxShadow(
                  color: c.shadow.withOpacity(c.shadowOpacity * 0.4),
                  blurRadius: 14,
                  offset: const Offset(0, 6),
                ),
              ],
            ),
            child: Column(
              children: [
                Row(
                  mainAxisAlignment: MainAxisAlignment.spaceBetween,
                  children: [
                    Text(tr('accuracy'), style: TextStyle(color: c.studyMuted)),
                    Text(
                      '$accuracy%',
                      style: TextStyle(
                        color: context.ink.accent,
                        fontWeight: FontWeight.w600,
                      ),
                    ),
                  ],
                ),
                Padding(
                  padding: const EdgeInsets.symmetric(vertical: 8),
                  child: Divider(color: c.studyText.withOpacity(0.08)),
                ),
                Row(
                  mainAxisAlignment: MainAxisAlignment.spaceBetween,
                  children: [
                    Text(tr('again'), style: TextStyle(color: c.studyMuted)),
                    Text('$again', style: TextStyle(color: c.studyText)),
                  ],
                ),
                const SizedBox(height: 6),
                Row(
                  mainAxisAlignment: MainAxisAlignment.spaceBetween,
                  children: [
                    Text(tr('remember'), style: TextStyle(color: c.studyMuted)),
                    Text('$remembered', style: TextStyle(color: c.studyText)),
                  ],
                ),
              ],
            ),
          ),
          const SizedBox(height: 22),
          Row(
            mainAxisAlignment: MainAxisAlignment.center,
            children: [
              CozyPressable(
                onTap: _load,
                scaleTo: 0.96,
                child: Container(
                  padding:
                      const EdgeInsets.symmetric(horizontal: 32, vertical: 12),
                  decoration: BoxDecoration(
                    color: c.card,
                    borderRadius: BorderRadius.circular(999),
                    border: Border.all(color: c.cardBorder),
                  ),
                  child: Text(tr('restart'), style: TextStyle(color: c.ink)),
                ),
              ),
              const SizedBox(width: 12),
              CozyPressable(
                onTap: () => Navigator.of(context).maybePop(),
                scaleTo: 0.96,
                child: Container(
                  padding:
                      const EdgeInsets.symmetric(horizontal: 32, vertical: 12),
                  decoration: BoxDecoration(
                    color: c.ctaBg,
                    borderRadius: BorderRadius.circular(999),
                  ),
                  child: Text(tr('back'), style: TextStyle(color: c.ctaText)),
                ),
              ),
            ],
          ),
        ],
      ),
    );
  }

  Widget _cardView() {
    final c = context.ink;
    final current = _current!;
    return Column(
      mainAxisSize: MainAxisSize.min,
      children: [
        ClipRRect(
          borderRadius: BorderRadius.circular(2),
          child: Container(
            height: 4,
            color: c.studyText.withOpacity(0.1),
            child: FractionallySizedBox(
              alignment: Alignment.centerLeft,
              widthFactor: _queue.isEmpty ? 0 : _index / _queue.length,
              child: Container(color: c.progressBar),
            ),
          ),
        ),
        const SizedBox(height: 12),
        Text(
          '${_index + 1} / ${_queue.length}',
          style: TextStyle(fontSize: 13, color: c.studyMuted),
        ),
        const SizedBox(height: 14),
        GestureDetector(
          onTap: _flip,
          child: Container(
            width: double.infinity,
            constraints: const BoxConstraints(minHeight: 300),
            padding: const EdgeInsets.all(24),
            decoration: BoxDecoration(
              color: c.studyCard,
              borderRadius: BorderRadius.circular(24),
              border: Border.all(color: c.cardBorder),
              boxShadow: [
                BoxShadow(
                  color: c.shadow.withOpacity(c.shadowOpacity * 0.45),
                  blurRadius: 18,
                  offset: const Offset(0, 8),
                ),
              ],
            ),
            child: Center(
              child: AnimatedSwitcher(
                duration: const Duration(milliseconds: 260),
                transitionBuilder: (child, animation) {
                  final rotate =
                      Tween<double>(begin: 0.5, end: 1).animate(animation);
                  return AnimatedBuilder(
                    animation: rotate,
                    child: child,
                    builder: (context, child) => Transform(
                      alignment: Alignment.center,
                      transform: Matrix4.identity()
                        ..setEntry(3, 2, 0.001)
                        ..rotateY((1 - rotate.value) * 3.14159),
                      child: Opacity(
                        opacity: rotate.value < 0.5 ? 0 : 1,
                        child: child,
                      ),
                    ),
                  );
                },
                child: _showAnswer
                    ? KeyedSubtree(
                        key: ValueKey('back-${current.card.id}'),
                        child: _backView(),
                      )
                    : KeyedSubtree(
                        key: ValueKey('front-${current.card.id}'),
                        child: _frontView(),
                      ),
              ),
            ),
          ),
        ),
      ],
    );
  }

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    return Scaffold(
      backgroundColor: c.studyBg,
      body: Stack(
        children: [
          const Positioned.fill(child: HomeBackdrop()),
          SafeArea(
            child: Column(
              children: [
                Padding(
                  padding: const EdgeInsets.fromLTRB(16, 6, 16, 8),
                  child: Row(
                    children: [
                      BackCircleButton(
                        onTap: () => Navigator.of(context).maybePop(),
                        color: c.studyMuted,
                      ),
                      const SizedBox(width: 10),
                      Expanded(
                        child: Text(
                          tr('studyTitle'),
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: serifText(
                            fontSize: 20,
                            fontWeight: FontWeight.w800,
                            color: c.studyText,
                            height: 1.2,
                          ),
                        ),
                      ),
                      _PillToggle(
                        label: _speakEnabled ? tr('voiceOn') : tr('voiceOff'),
                        active: _speakEnabled,
                        onTap: _toggleSpeak,
                      ),
                      const SizedBox(width: 6),
                      _PillToggle(
                        label: _studyMode == 'en-zh'
                            ? tr('studyModeEnZh')
                            : tr('studyModeZhEn'),
                        active: _studyMode == 'zh-en',
                        onTap: _toggleMode,
                      ),
                    ],
                  ),
                ),
                Expanded(
                  child: CozySwitcher(
                    duration: const Duration(milliseconds: 300),
                    offset: const Offset(0, 0.02),
                    scale: 0.99,
                    child: Center(
                      child: SingleChildScrollView(
                        key: ValueKey(_loading
                            ? 'study-loading'
                            : _current == null
                                ? 'study-done'
                                : 'study-card'),
                        padding: const EdgeInsets.all(20),
                        child: _loading
                            ? Text(
                                key: const ValueKey('study-loading-text'),
                                tr('studyLoading'),
                                style: TextStyle(color: c.studyMuted),
                              )
                            : _current == null
                                ? KeyedSubtree(
                                    key: const ValueKey('study-done-view'),
                                    child: _doneView(),
                                  )
                                : KeyedSubtree(
                                    key: ValueKey(
                                      'study-card-$_index-$_studyMode',
                                    ),
                                    child: _cardView(),
                                  ),
                      ),
                    ),
                  ),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

class _PillToggle extends StatelessWidget {
  const _PillToggle({
    required this.label,
    required this.active,
    required this.onTap,
  });

  final String label;
  final bool active;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    return CozyPressable(
      onTap: onTap,
      scaleTo: 0.94,
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 9, vertical: 5),
        decoration: BoxDecoration(
          color: active ? c.card : Colors.transparent,
          borderRadius: BorderRadius.circular(999),
          border: Border.all(color: active ? c.cardBorder : c.border),
        ),
        child: Text(
          label,
          style: TextStyle(
            fontSize: 11,
            fontWeight: FontWeight.w800,
            color: active ? c.ink : c.inkMuted,
          ),
        ),
      ),
    );
  }
}
