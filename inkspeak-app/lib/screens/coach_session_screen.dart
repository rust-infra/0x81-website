import 'dart:async';
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:path_provider/path_provider.dart';
import 'package:provider/provider.dart';
import 'package:record/record.dart';
import 'package:speech_to_text/speech_to_text.dart' as stt;

import '../core/api.dart';
import '../core/api_client.dart';
import '../core/coach_logic.dart';
import '../core/coach_storage.dart';
import '../core/context_ext.dart';
import '../core/i18n.dart';
import '../core/models.dart';
import '../core/page_transitions.dart';
import '../core/speech_service.dart';
import '../core/theme.dart';
import '../widgets/coach_ui.dart';
import '../widgets/common.dart';
import '../widgets/cozy_ui.dart';
import '../widgets/home_diorama.dart';
import 'coach_summary_screen.dart';

class CoachSessionScreen extends StatefulWidget {
  const CoachSessionScreen({
    super.key,
    required this.scenarioId,
    this.interviewKind,
    this.interviewProfile,
  });

  final String scenarioId;
  final String? interviewKind;
  final String? interviewProfile;

  @override
  State<CoachSessionScreen> createState() => _CoachSessionScreenState();
}

class _CoachSessionScreenState extends State<CoachSessionScreen>
    with WidgetsBindingObserver {
  final _inputController = TextEditingController();
  final _scrollController = ScrollController();
  final _speech = stt.SpeechToText();
  AudioRecorder? _recorder;
  String? _recordingPath;

  /// 服务端是否配置了 STT；`null` 表示尚未拿到（请求在途或上次失败）。
  /// 点麦克风时若仍为 `null`/`false`，会重新拉一次 quota 再决定路径，
  /// 避免旧页面把「未配置」缓存到下次打开。
  bool? _sttConfigured;
  Future<bool>? _sttSync;
  bool _transcribing = false;
  CoachScenario? _scenario;
  List<CoachSessionTurn> _history = [];
  String _mode = 'feedback';
  int _turnIndex = 0;
  bool _limitReached = false;
  bool _autoPlay = true;
  String _coachVoice = 'global';
  int _startedAt = DateTime.now().millisecondsSinceEpoch;
  bool _loading = true;
  bool _sending = false;
  bool _thinking = false;
  bool _listening = false;
  bool _speechReady = false;
  bool _draftReady = false;
  bool _exiting = false;
  bool _allowPop = false;
  String _pendingRetryText = '';
  String? _turnError;
  bool _mounted = true;

  bool get _interviewMode => widget.interviewKind != null;

  @override
  void initState() {
    super.initState();
    _startedAt = DateTime.now().millisecondsSinceEpoch;
    if (_interviewMode) _mode = 'immersion';
    _load();
    WidgetsBinding.instance.addObserver(this);
    unawaited(_syncSttConfigured());
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    // 从后台回来（或切回 App）时重新确认一次 STT 配置，避免沿用旧值。
    if (state == AppLifecycleState.resumed) {
      unawaited(_syncSttConfigured());
    }
  }

  /// 读取 `/api/coach/quota` 里的 `stt_configured`：决定麦克风走服务端转写
  /// 还是系统语音识别。失败时保持上一次的值（首次失败则为 `null`）。
  Future<bool> _syncSttConfigured() {
    // 并发调用共用同一个在途请求。
    final pending = _sttSync;
    if (pending != null) return pending;
    final future = _fetchSttConfigured();
    _sttSync = future;
    return future.whenComplete(() {
      if (identical(_sttSync, future)) _sttSync = null;
    });
  }

  Future<bool> _fetchSttConfigured() async {
    try {
      final quota = await context.read<InkApi>().getCoachQuota();
      if (!mounted) return _sttConfigured ?? false;
      _sttConfigured = quota.sttConfigured;
      return quota.sttConfigured;
    } catch (_) {
      // 请求失败：保留上次已知值；仍未知则返回 false。
      return _sttConfigured ?? false;
    }
  }

  /// 点麦克风前先确保拿到最新的 STT 配置：已知为 true 直接用；
  /// 否则重新拉一次（修复「旧页面缓存 false / init 时请求失败」）。
  Future<bool> _ensureSttConfigured() async {
    if (_sttConfigured == true) return true;
    return _syncSttConfigured();
  }

  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    _mounted = false;
    _speech.cancel();
    try {
      _recorder?.cancel();
    } catch (_) {}
    _recorder?.dispose();
    SpeechService.instance.stopSpeaking();
    _inputController.dispose();
    _scrollController.dispose();
    super.dispose();
  }

  Future<void> _load() async {
    final api = context.read<InkApi>();
    final locale = context.localeController.code;
    List<CoachScenario> presets;
    try {
      presets = await api.listCoachScenarios(locale);
    } catch (_) {
      presets = const [];
    }
    final custom = await CoachStorage.loadCustomScenarios();
    final draft = await CoachStorage.loadSessionDraft();
    final prefs = await CoachStorage.loadPrefs();
    if (!_mounted) return;
    final matches = [...presets, ...custom]
        .where((s) => s.id == widget.scenarioId)
        .toList();
    if (matches.isEmpty) {
      setState(() => _loading = false);
      return;
    }
    final scenario = matches.first;
    final resume = CoachDraft.restorable(
        draft, widget.scenarioId, DateTime.now().millisecondsSinceEpoch);
    final List<CoachSessionTurn> history;
    var turnIndex = 0;
    var startedAt = _startedAt;
    var mode = _interviewMode ? 'immersion' : prefs.defaultMode;
    var pending = '';
    if (resume != null) {
      history = [...resume.history];
      turnIndex = resume.turnIndex;
      startedAt = resume.startedAt;
      mode = resume.mode;
      pending = resume.pendingText ?? '';
    } else {
      history = CoachTurnFlow.openingHistory(scenario);
    }
    setState(() {
      _scenario = scenario;
      _history = history;
      _turnIndex = turnIndex;
      _startedAt = startedAt;
      _mode = mode;
      _pendingRetryText = pending;
      _turnError = pending.isNotEmpty ? tr('coachPendingDraftNotice') : null;
      _autoPlay = prefs.autoPlay;
      _coachVoice = prefs.coachVoice;
      _limitReached = turnLimitReached(turnIndex, scenario.maxTurns);
      _loading = false;
      _draftReady = true;
    });
    _persistDraft();
    _scrollToBottom();
  }

  InterviewContext? _interviewContext() {
    final kind = widget.interviewKind;
    final profile = widget.interviewProfile;
    if (kind == null || profile == null) return null;
    final normalized = kind == 'job' || kind == 'resume_job' ? kind : 'resume';
    return InterviewContext(kind: normalized, profile: profile);
  }

  void _persistDraft() {
    final scenario = _scenario;
    if (!_draftReady || scenario == null || _exiting) return;
    final draft = CoachDraft.build(
      scenarioId: scenario.id,
      history: _history,
      pendingRetryText: _pendingRetryText,
      turnIndex: _turnIndex,
      mode: _mode,
      startedAt: _startedAt,
      savedAt: DateTime.now().millisecondsSinceEpoch,
    );
    if (draft == null) return;
    unawaited(CoachStorage.saveSessionDraft(draft));
  }

  void _scrollToBottom() {
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (!_scrollController.hasClients) return;
      _scrollController.animateTo(
        _scrollController.position.maxScrollExtent,
        duration: const Duration(milliseconds: 220),
        curve: Curves.easeOut,
      );
    });
  }

  Future<void> _play(String text) async {
    final scenario = _scenario;
    if (scenario == null || text.trim().isEmpty) return;
    await SpeechService.instance.speak(
      text,
      language: scenario.persona.locale,
      scenarioGender: _coachVoice == 'global' ? null : _coachVoice,
    );
  }

  /// 麦克风入口：服务端已配置 STT 时走录音上传转写，否则用系统语音识别。
  /// 先确认最新的 `stt_configured`（未知时现场补拉一次），避免旧页面误走系统识别。
  Future<void> _toggleMic() async {
    // 正在录音/转写时不要重新拉配置，否则会把正在进行的状态打乱。
    if (_listening || _transcribing) {
      if (_sttConfigured ?? false) {
        await _toggleServerMic();
      } else {
        await _toggleSystemMic();
      }
      return;
    }
    final useServer = await _ensureSttConfigured();
    if (!mounted) return;
    if (useServer) {
      await _toggleServerMic();
    } else {
      await _toggleSystemMic();
    }
  }

  /// 服务端转写：点一下开始录音，再点一下停止上传 `POST /api/coach/transcribe`，
  /// 成功则写入输入框并自动进入待发送状态；失败时提示并保留键盘输入。
  Future<void> _toggleServerMic() async {
    if (_transcribing) return;
    final recorder = _recorder ??= AudioRecorder();
    if (_listening) {
      if (mounted) setState(() => _listening = false);
      final path = await _stopRecorder(recorder);
      if (path == null || path.isEmpty) {
        if (mounted) showToast(context, tr('coachMicError'));
        return;
      }
      if (mounted) setState(() => _transcribing = true);
      try {
        final bytes = await File(path).readAsBytes();
        try {
          await File(path).delete();
        } catch (_) {}
        if (!mounted || bytes.isEmpty) return;
        final api = context.read<InkApi>();
        final language = _scenario?.persona.locale ?? 'en-US';
        final text = await api.transcribeAudio(
          bytes,
          filename: 'speech.m4a',
          mimeType: 'audio/mp4',
          language: language,
        );
        if (!mounted) return;
        final trimmed = text.trim();
        if (trimmed.isEmpty) {
          showToast(context, tr('coachMicError'));
          return;
        }
        _inputController.text = trimmed;
        _inputController.selection = TextSelection.fromPosition(
          TextPosition(offset: trimmed.length),
        );
        setState(() {});
      } on ApiException catch (error) {
        if (!mounted) return;
        // 服务端 STT 被关闭（503）：下次改走系统识别，并提示本次失败。
        if (error.status == 503) _sttConfigured = false;
        showToast(context, tr('coachMicError'));
      } catch (_) {
        if (mounted) showToast(context, tr('coachMicError'));
      } finally {
        if (mounted) {
          setState(() => _transcribing = false);
        } else {
          _transcribing = false;
        }
      }
      return;
    }
    await SpeechService.instance.stopSpeaking();
    try {
      final hasPermission = await recorder.hasPermission();
      if (!hasPermission) {
        if (mounted) showToast(context, tr('coachMicPermissionDenied'));
        return;
      }
      _recordingPath = null;
      final dir = await getTemporaryDirectory();
      final path =
          '${dir.path}/coach_${DateTime.now().millisecondsSinceEpoch}.m4a';
      await recorder.start(
        const RecordConfig(
          encoder: AudioEncoder.aacLc,
          sampleRate: 16000,
          numChannels: 1,
        ),
        path: path,
      );
      _recordingPath = path;
      if (mounted) setState(() => _listening = true);
    } catch (_) {
      if (mounted) {
        setState(() => _listening = false);
        showToast(context, tr('coachMicError'));
      }
    }
  }

  Future<String?> _stopRecorder(AudioRecorder recorder) async {
    try {
      await recorder.stop();
    } catch (_) {}
    final path = _recordingPath;
    _recordingPath = null;
    return path;
  }

  /// 系统语音识别（`speech_to_text`）：没有配置服务端 STT 时的原有路径。
  Future<void> _toggleSystemMic() async {
    if (_listening) {
      try {
        await _speech.stop();
      } catch (_) {}
      if (mounted) setState(() => _listening = false);
      return;
    }
    await SpeechService.instance.stopSpeaking();
    if (!_speechReady) {
      try {
        _speechReady = await _speech.initialize(
          onStatus: (status) {
            if (!mounted) return;
            if (status == stt.SpeechToText.doneStatus ||
                status == stt.SpeechToText.notListeningStatus) {
              if (_listening) setState(() => _listening = false);
            }
          },
          onError: (error) {
            if (!mounted) return;
            if (_listening) setState(() => _listening = false);
            showToast(context, tr('coachMicError'));
          },
        );
      } catch (_) {
        _speechReady = false;
      }
      if (!_speechReady) {
        if (mounted) showToast(context, tr('coachVoiceUnavailable'));
        return;
      }
    }
    final locale = (_scenario?.persona.locale ?? 'en-US').replaceAll('-', '_');
    try {
      await _speech.listen(
        onResult: (result) {
          if (!mounted) return;
          _inputController.text = result.recognizedWords;
          _inputController.selection = TextSelection.fromPosition(
            TextPosition(offset: _inputController.text.length),
          );
          if (result.finalResult && _listening) {
            setState(() => _listening = false);
          }
        },
        listenOptions: stt.SpeechListenOptions(
          cancelOnError: true,
          partialResults: true,
          listenMode: stt.ListenMode.dictation,
          pauseFor: const Duration(seconds: 3),
          listenFor: const Duration(seconds: 60),
          localeId: locale,
        ),
      );
      // The plugin may report `done`/error before `listen()` resolves; only
      // flip the mic state on if the recognizer is still actually listening.
      if (mounted && _speech.isListening) {
        setState(() => _listening = true);
      } else if (mounted && !_listening) {
        setState(() => _listening = false);
      }
    } catch (_) {
      if (mounted) {
        setState(() => _listening = false);
        showToast(context, tr('coachMicError'));
      }
    }
  }

  Future<void> _submit({String? overrideText}) async {
    final scenario = _scenario;
    if (scenario == null || _limitReached || _sending) return;
    final text = (overrideText ?? _inputController.text).trim();
    if (text.isEmpty) return;
    if (_pendingRetryText.isNotEmpty && text != _pendingRetryText) {
      showToast(context, tr('coachPendingDraftNotice'));
      return;
    }
    if (_listening) {
      if (_sttConfigured ?? false) {
        try {
          await _recorder?.cancel();
        } catch (_) {}
        final path = _recordingPath;
        _recordingPath = null;
        if (path != null) {
          try {
            await File(path).delete();
          } catch (_) {}
        }
      } else {
        try {
          await _speech.stop();
        } catch (_) {}
      }
      if (mounted) setState(() => _listening = false);
    }
    await SpeechService.instance.stopSpeaking();
    final historyBefore = [..._history];
    final plan = CoachTurnFlow.submit(_history, text);
    setState(() {
      _sending = true;
      _thinking = true;
      _turnError = null;
      _pendingRetryText = '';
      _inputController.clear();
      _history = plan.nextHistory;
    });
    _scrollToBottom();
    _persistDraft();
    if (!mounted) return;
    final api = context.read<InkApi>();
    final localeCode = context.read<LocaleController>().code;
    try {
      final response = await api.postCoachTurn(
        scenario: scenario,
        history: plan.requestHistory,
        userText: text,
        completedTurns: _turnIndex,
        coachMode: _mode,
        locale: localeCode,
        interview: _interviewContext(),
      );
      if (!mounted) return;
      final result = CoachTurnFlow.applyReply(
        plan,
        response,
        mode: _mode,
        maxTurns: scenario.maxTurns,
      );
      setState(() {
        _history = result.history;
        _turnIndex = result.turnIndex;
        _limitReached = result.limitReached;
        _sending = false;
        _thinking = false;
      });
      _persistDraft();
      _scrollToBottom();
      if (_autoPlay) {
        await _play(response.reply);
      }
    } catch (error) {
      if (!mounted) return;
      setState(() {
        _history = historyBefore;
        _pendingRetryText = text;
        _turnError = error.toString();
        _sending = false;
        _thinking = false;
      });
      _scrollToBottom();
    }
  }

  Future<void> _finishToSummary() async {
    final scenario = _scenario;
    if (scenario == null) return;
    setState(() {
      _exiting = true;
      _allowPop = true;
    });
    await CoachStorage.clearSessionDraft();
    if (!mounted) return;
    Navigator.of(context).pushReplacement(
      CozyPageRoute(
        builder: (_) => CoachSummaryScreen(
          scenario: scenario,
          history: [..._history],
          startedAt: _startedAt,
          interview: _interviewContext(),
        ),
      ),
    );
  }

  Future<void> _showEndSheet() async {
    final scenario = _scenario;
    if (scenario == null) return;
    if (!hasUserTurn(_history)) {
      setState(() => _allowPop = true);
      Navigator.of(context).maybePop();
      return;
    }
    await showModalBottomSheet<void>(
      context: context,
      builder: (sheetContext) {
        final c = sheetContext.ink;
        return SafeArea(
          top: false,
          child: Padding(
            padding: const EdgeInsets.fromLTRB(18, 10, 18, 24),
            child: Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                Center(
                  child: Container(
                    width: 42,
                    height: 4,
                    decoration: BoxDecoration(
                      color: c.divider,
                      borderRadius: BorderRadius.circular(2),
                    ),
                  ),
                ),
                const SizedBox(height: 16),
                Center(
                  child: Container(
                    width: 52,
                    height: 52,
                    alignment: Alignment.center,
                    decoration: BoxDecoration(
                      color: c.amberSoft,
                      shape: BoxShape.circle,
                    ),
                    child: Icon(
                      Icons.flag_rounded,
                      color: c.amberDeep,
                      size: 24,
                    ),
                  ),
                ),
                const SizedBox(height: 10),
                Text(
                  tr('coachEndConfirm'),
                  textAlign: TextAlign.center,
                  style: serifText(
                    fontSize: 19,
                    fontWeight: FontWeight.w800,
                    color: c.ink,
                  ),
                ),
                const SizedBox(height: 6),
                Text(
                  tr('coachEndMessage'),
                  textAlign: TextAlign.center,
                  style: TextStyle(
                    fontSize: 12,
                    height: 1.5,
                    color: c.inkMuted,
                  ),
                ),
                const SizedBox(height: 18),
                CozyPrimaryButton(
                  label: tr('coachFinishNow'),
                  icon: Icons.auto_awesome_rounded,
                  onTap: () {
                    Navigator.of(sheetContext).pop();
                    _finishToSummary();
                  },
                ),
                const SizedBox(height: 9),
                CozySecondaryButton(
                  label: tr('coachContinuePractice'),
                  onTap: () => Navigator.of(sheetContext).pop(),
                ),
                const SizedBox(height: 8),
                Center(
                  child: CozyPressable(
                    onTap: () async {
                      Navigator.of(sheetContext).pop();
                      setState(() {
                        _exiting = true;
                        _allowPop = true;
                      });
                      await CoachStorage.clearSessionDraft();
                      if (mounted) Navigator.of(context).maybePop();
                    },
                    scaleTo: 0.95,
                    semanticLabel: tr('coachDiscardSession'),
                    child: Padding(
                      padding: const EdgeInsets.symmetric(
                        horizontal: 10,
                        vertical: 6,
                      ),
                      child: Column(
                        children: [
                          Text(
                            tr('coachDiscardSession'),
                            style: TextStyle(
                              color: c.accentDeep,
                              fontWeight: FontWeight.w800,
                              fontSize: 12,
                            ),
                          ),
                          const SizedBox(height: 2),
                          Text(
                            tr('coachDiscardSessionHint'),
                            style: TextStyle(
                              fontSize: 10.5,
                              color: c.inkMuted,
                            ),
                          ),
                        ],
                      ),
                    ),
                  ),
                ),
              ],
            ),
          ),
        );
      },
    );
  }

  Widget _feedbackCard(CoachFeedback feedback, {required bool defaultOpen}) {
    final c = context.ink;
    if (feedback.corrections.isEmpty &&
        feedback.betterPhrasing == null &&
        feedback.expressions.isEmpty) {
      return const SizedBox.shrink();
    }
    return Container(
      margin: const EdgeInsets.only(top: 8),
      padding: const EdgeInsets.only(top: 8),
      decoration: BoxDecoration(
        border: Border(top: BorderSide(color: c.line)),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Icon(Icons.spellcheck_rounded, size: 13, color: c.sageDeep),
              const SizedBox(width: 5),
              Text(
                tr('coachCorrectionsInline'),
                style: TextStyle(
                  fontSize: 10,
                  fontWeight: FontWeight.w800,
                  letterSpacing: 0.5,
                  color: c.sageDeep,
                ),
              ),
            ],
          ),
          if (feedback.corrections.isNotEmpty) ...[
            const SizedBox(height: 6),
            for (final correction in feedback.corrections) ...[
              Text(
                correction.original,
                style: TextStyle(
                  fontSize: 11.5,
                  height: 1.4,
                  color: c.inkMuted,
                  decoration: TextDecoration.lineThrough,
                ),
              ),
              const SizedBox(height: 1),
              Text(
                correction.corrected,
                style: TextStyle(
                  fontSize: 12.5,
                  height: 1.4,
                  fontWeight: FontWeight.w800,
                  color: c.sageDeep,
                ),
              ),
              if (correction.explanationZh != null &&
                  correction.explanationZh!.isNotEmpty)
                Padding(
                  padding: const EdgeInsets.only(top: 2, bottom: 5),
                  child: Text(
                    correction.explanationZh!,
                    style: TextStyle(
                      fontSize: 10.5,
                      height: 1.45,
                      color: c.inkLight,
                    ),
                  ),
                )
              else
                const SizedBox(height: 5),
            ],
          ],
          if (feedback.betterPhrasing != null) ...[
            const SizedBox(height: 3),
            Text(
              tr('coachBetterPhrasing'),
              style: TextStyle(
                fontSize: 10,
                fontWeight: FontWeight.w800,
                letterSpacing: 0.4,
                color: c.accentDeep,
              ),
            ),
            const SizedBox(height: 3),
            Text(
              feedback.betterPhrasing!.original,
              style: TextStyle(
                fontSize: 11.5,
                height: 1.4,
                color: c.inkMuted,
                decoration: TextDecoration.lineThrough,
              ),
            ),
            Text(
              feedback.betterPhrasing!.natural,
              style: TextStyle(
                fontSize: 12.5,
                height: 1.4,
                fontWeight: FontWeight.w800,
                color: c.sageDeep,
              ),
            ),
            if (feedback.betterPhrasing!.noteZh != null &&
                feedback.betterPhrasing!.noteZh!.isNotEmpty)
              Padding(
                padding: const EdgeInsets.only(top: 2),
                child: Text(
                  feedback.betterPhrasing!.noteZh!,
                  style: TextStyle(
                    fontSize: 10.5,
                    height: 1.45,
                    color: c.inkLight,
                  ),
                ),
              ),
          ],
          if (feedback.expressions.isNotEmpty) ...[
            const SizedBox(height: 7),
            Text(
              tr('coachExpressions'),
              style: TextStyle(
                fontSize: 10,
                fontWeight: FontWeight.w800,
                letterSpacing: 0.4,
                color: c.accentDeep,
              ),
            ),
            for (final expression in feedback.expressions)
              Padding(
                padding: const EdgeInsets.only(top: 5),
                child: CozyPressable(
                  onTap: () => _play(expression.en),
                  scaleTo: 0.98,
                  semanticLabel: '${tr('coachReplay')}: ${expression.en}',
                  child: Container(
                    padding: const EdgeInsets.symmetric(
                      horizontal: 8,
                      vertical: 6,
                    ),
                    decoration: BoxDecoration(
                      color: c.chipBg,
                      borderRadius: BorderRadius.circular(10),
                    ),
                    child: Row(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Expanded(
                          child: Column(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              Text(
                                expression.en,
                                style: TextStyle(
                                  fontSize: 12,
                                  height: 1.4,
                                  fontWeight: FontWeight.w700,
                                  color: c.ink,
                                ),
                              ),
                              if (expression.zh.isNotEmpty)
                                Text(
                                  expression.zh,
                                  style: TextStyle(
                                    fontSize: 10.5,
                                    height: 1.4,
                                    color: c.inkLight,
                                  ),
                                ),
                            ],
                          ),
                        ),
                        const SizedBox(width: 6),
                        Icon(
                          Icons.volume_up_outlined,
                          size: 14,
                          color: c.inkMuted,
                        ),
                      ],
                    ),
                  ),
                ),
              ),
          ],
        ],
      ),
    );
  }

  Widget _nextLinesCard(List<CoachExpression> lines) {
    if (lines.isEmpty) return const SizedBox.shrink();
    final c = context.ink;
    return Container(
      margin: const EdgeInsets.only(top: 7),
      padding: const EdgeInsets.only(top: 7),
      decoration: BoxDecoration(
        border: Border(top: BorderSide(color: c.line)),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Icon(
                Icons.chat_bubble_outline_rounded,
                size: 12,
                color: c.accentDeep,
              ),
              const SizedBox(width: 5),
              Text(
                tr('coachNextLines'),
                style: TextStyle(
                  fontSize: 10,
                  fontWeight: FontWeight.w800,
                  letterSpacing: 0.5,
                  color: c.accentDeep,
                ),
              ),
            ],
          ),
          for (final line in lines)
            Padding(
              padding: const EdgeInsets.only(top: 6),
              child: CozyPressable(
                onTap: () => _play(line.en),
                scaleTo: 0.98,
                semanticLabel: '${tr('coachReplay')}: ${line.en}',
                child: Container(
                  padding: const EdgeInsets.symmetric(
                    horizontal: 8,
                    vertical: 6,
                  ),
                  decoration: BoxDecoration(
                    color: c.chipBg,
                    borderRadius: BorderRadius.circular(11),
                  ),
                  child: Row(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Expanded(
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Text(
                              line.en,
                              style: TextStyle(
                                fontSize: 12,
                                height: 1.4,
                                fontWeight: FontWeight.w700,
                                color: c.ink,
                              ),
                            ),
                            if (line.zh.isNotEmpty)
                              Text(
                                line.zh,
                                style: TextStyle(
                                  fontSize: 10.5,
                                  height: 1.4,
                                  color: c.inkLight,
                                ),
                              ),
                          ],
                        ),
                      ),
                      const SizedBox(width: 6),
                      Icon(
                        Icons.volume_up_outlined,
                        size: 14,
                        color: c.inkMuted,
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

  Widget _message(int index, int lastCoachIndex, int lastFeedbackIndex) {
    final c = context.ink;
    final turn = _history[index];
    final isUser = turn.role == 'user';
    final previous = index > 0 ? _history[index - 1] : null;
    final startsTurn = previous == null || previous.role != turn.role;
    final latestCoach = !isUser && index == lastCoachIndex;
    final personaName = _scenario?.persona.name ?? 'C';

    final bubble = Container(
      constraints: BoxConstraints(
        maxWidth: MediaQuery.of(context).size.width * 0.80,
      ),
      padding: const EdgeInsets.symmetric(horizontal: 11, vertical: 9),
      decoration: BoxDecoration(
        color: isUser ? c.accentSoft : c.card,
        borderRadius: BorderRadius.only(
          topLeft: const Radius.circular(18),
          topRight: const Radius.circular(18),
          bottomLeft: Radius.circular(isUser ? 18 : 5),
          bottomRight: Radius.circular(isUser ? 5 : 18),
        ),
        border: Border.all(
          color: isUser
              ? c.accent.withOpacity(c.isDark ? 0.35 : 0.22)
              : c.cardBorder,
        ),
        boxShadow: isUser
            ? null
            : [
                BoxShadow(
                  color: c.shadow.withOpacity(c.shadowOpacity * 0.28),
                  blurRadius: 10,
                  offset: const Offset(0, 4),
                ),
              ],
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            turn.content,
            style: TextStyle(
              fontSize: 13.5,
              height: 1.45,
              fontWeight: FontWeight.w600,
              color: c.ink,
            ),
          ),
          if (turn.matchedSuggestion != null)
            Container(
              margin: const EdgeInsets.only(top: 8),
              padding: const EdgeInsets.all(8),
              decoration: BoxDecoration(
                color: c.cardAlt,
                borderRadius: BorderRadius.circular(10),
                border: Border.all(color: c.cardBorder),
              ),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Row(
                    children: [
                      Icon(
                        Icons.chat_bubble_outline_rounded,
                        size: 12,
                        color: c.accentDeep,
                      ),
                      const SizedBox(width: 4),
                      Text(
                        tr('coachUsedSuggestion'),
                        style: TextStyle(
                          fontSize: 10,
                          fontWeight: FontWeight.w800,
                          color: c.accentDeep,
                        ),
                      ),
                    ],
                  ),
                  const SizedBox(height: 3),
                  Text(
                    turn.matchedSuggestion!.en,
                    style: TextStyle(
                      fontSize: 12.5,
                      height: 1.4,
                      color: c.ink,
                    ),
                  ),
                ],
              ),
            ),
          if (turn.contentZh != null && turn.contentZh!.isNotEmpty)
            Padding(
              padding: const EdgeInsets.only(top: 5),
              child: Text(
                turn.contentZh!,
                style: TextStyle(
                  fontSize: 11.5,
                  height: 1.4,
                  color: c.inkMuted,
                ),
              ),
            ),
          if (latestCoach)
            Padding(
              padding: const EdgeInsets.only(top: 8),
              child: CozyPressable(
                onTap: () => _play(turn.content),
                scaleTo: 0.93,
                semanticLabel: tr('coachReplayLast'),
                child: Container(
                  padding: const EdgeInsets.symmetric(
                    horizontal: 8,
                    vertical: 4,
                  ),
                  decoration: BoxDecoration(
                    color: c.chipBg,
                    borderRadius: BorderRadius.circular(999),
                    border: Border.all(color: c.line),
                  ),
                  child: Row(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      Icon(
                        Icons.volume_up_outlined,
                        size: 13,
                        color: c.inkLight,
                      ),
                      const SizedBox(width: 4),
                      Text(
                        tr('coachReplay'),
                        style: TextStyle(
                          fontSize: 10.5,
                          fontWeight: FontWeight.w700,
                          color: c.inkLight,
                        ),
                      ),
                    ],
                  ),
                ),
              ),
            ),
          if (isUser && turn.feedback != null && _mode != 'immersion')
            _feedbackCard(
              turn.feedback!,
              defaultOpen: index == lastFeedbackIndex,
            ),
          if (latestCoach && (turn.nextLines?.isNotEmpty ?? false))
            _nextLinesCard(turn.nextLines!),
        ],
      ),
    );

    final topGap = startsTurn && index > 0 ? 11.0 : 4.0;
    if (isUser) {
      return Padding(
        padding: EdgeInsets.only(top: topGap, bottom: 4),
        child: Align(alignment: Alignment.centerRight, child: bubble),
      );
    }
    return Padding(
      padding: EdgeInsets.only(top: topGap, bottom: 4),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          if (startsTurn)
            Padding(
              padding: const EdgeInsets.only(top: 2, right: 7),
              child: PersonaAvatar(
                name: personaName,
                size: 28,
                tone: CozyTone.sky,
              ),
            )
          else
            const SizedBox(width: 35),
          Flexible(child: bubble),
        ],
      ),
    );
  }

  Widget _buildComposer(BuildContext context) {
    final c = context.ink;
    return Container(
      padding: const EdgeInsets.fromLTRB(12, 8, 12, 10),
      decoration: BoxDecoration(
        color: c.paper.withOpacity(0.96),
        border: Border(top: BorderSide(color: c.line)),
      ),
      child: _limitReached
          ? Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                Container(
                  padding: const EdgeInsets.all(11),
                  decoration: BoxDecoration(
                    color: c.amberSoft,
                    borderRadius: BorderRadius.circular(16),
                    border: Border.all(color: c.noticeBorder),
                  ),
                  child: Row(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Icon(Icons.flag_rounded, size: 16, color: c.amberDeep),
                      const SizedBox(width: 7),
                      Expanded(
                        child: Text(
                          tr('coachTurnLimitReached'),
                          style: TextStyle(
                            fontSize: 11.5,
                            height: 1.45,
                            color: c.inkLight,
                          ),
                        ),
                      ),
                    ],
                  ),
                ),
                const SizedBox(height: 8),
                CozyPrimaryButton(
                  label: tr('coachFinishNow'),
                  icon: Icons.auto_awesome_rounded,
                  onTap: _finishToSummary,
                ),
              ],
            )
          : Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                Row(
                  crossAxisAlignment: CrossAxisAlignment.end,
                  children: [
                    Expanded(
                      child: Container(
                        constraints: const BoxConstraints(maxHeight: 124),
                        padding: const EdgeInsets.symmetric(horizontal: 14),
                        decoration: BoxDecoration(
                          color: c.card,
                          borderRadius: BorderRadius.circular(22),
                          border: Border.all(color: c.cardBorder),
                          boxShadow: [
                            BoxShadow(
                              color:
                                  c.shadow.withOpacity(c.shadowOpacity * 0.24),
                              blurRadius: 10,
                              offset: const Offset(0, 4),
                            ),
                          ],
                        ),
                        child: TextField(
                          controller: _inputController,
                          minLines: 1,
                          maxLines: 4,
                          enabled: !_sending,
                          textInputAction: TextInputAction.send,
                          onSubmitted: (_) => _submit(),
                          decoration: InputDecoration(
                            hintText: tr('coachInputPlaceholder'),
                            filled: false,
                            border: InputBorder.none,
                            enabledBorder: InputBorder.none,
                            focusedBorder: InputBorder.none,
                            disabledBorder: InputBorder.none,
                            isDense: true,
                            contentPadding:
                                const EdgeInsets.symmetric(vertical: 12),
                          ),
                          style: TextStyle(
                            fontSize: 14,
                            height: 1.4,
                            color: c.ink,
                          ),
                        ),
                      ),
                    ),
                    const SizedBox(width: 8),
                    _SessionCircleButton(
                      icon: _listening
                          ? Icons.stop_rounded
                          : Icons.mic_none_rounded,
                      background: _listening ? c.accent : c.card,
                      foreground: _listening ? c.ctaText : c.accentDeep,
                      borderColor: _listening ? c.accent : c.cardBorder,
                      onTap: _transcribing ? null : _toggleMic,
                      busy: _transcribing,
                      semanticLabel: _listening
                          ? tr('coachListening')
                          : tr('coachVoiceInput'),
                    ),
                    const SizedBox(width: 8),
                    _SessionCircleButton(
                      icon: Icons.arrow_upward_rounded,
                      background: c.ctaBg,
                      foreground: c.ctaText,
                      borderColor: null,
                      onTap: _sending ? null : () => _submit(),
                      semanticLabel: tr('coachSend'),
                      busy: _sending,
                    ),
                  ],
                ),
                const SizedBox(height: 6),
                Text(
                  _interviewMode
                      ? tr('coachInterviewModeHint')
                      : tr('coachKeyboardHint'),
                  textAlign: TextAlign.center,
                  style: TextStyle(
                    fontSize: 10.5,
                    height: 1.3,
                    color: c.inkMuted,
                  ),
                ),
              ],
            ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final scenario = _scenario;
    final lastCoachIndex =
        _history.lastIndexWhere((turn) => turn.role == 'coach');
    final lastFeedbackIndex = latestFeedbackTurnIndex(_history);
    final reduceMotion = MediaQuery.of(context).disableAnimations;
    return PopScope(
      canPop: _allowPop || !hasUserTurn(_history),
      onPopInvokedWithResult: (didPop, result) {
        if (didPop) return;
        _showEndSheet();
      },
      child: Scaffold(
        backgroundColor: c.paper,
        body: Stack(
          children: [
            const Positioned.fill(child: HomeBackdrop()),
            SafeArea(
              child: Column(
                children: [
                  Padding(
                    padding: const EdgeInsets.fromLTRB(12, 4, 12, 8),
                    child: Row(
                      children: [
                        CozyBackButton(
                          onTap: () => Navigator.of(context).maybePop(),
                        ),
                        const SizedBox(width: 10),
                        Expanded(
                          child: Column(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              Text(
                                scenario?.title ?? tr('coachPageTitle'),
                                maxLines: 1,
                                overflow: TextOverflow.ellipsis,
                                style: serifText(
                                  fontSize: 16.5,
                                  fontWeight: FontWeight.w800,
                                  color: c.ink,
                                  height: 1.25,
                                ),
                              ),
                              if (scenario != null)
                                Padding(
                                  padding: const EdgeInsets.only(top: 1),
                                  child: Text(
                                    '${scenario.persona.name} · ${scenario.persona.role} · ${scenario.persona.locale}',
                                    maxLines: 1,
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
                        ),
                        const SizedBox(width: 8),
                        if (_interviewMode)
                          CozyBadge(
                            label: tr('coachImmersion'),
                            tone: CozyTone.amber,
                          )
                        else
                          CozyPressable(
                            onTap: () => setState(
                              () => _mode = _mode == 'feedback'
                                  ? 'immersion'
                                  : 'feedback',
                            ),
                            scaleTo: 0.94,
                            semanticLabel: _mode == 'feedback'
                                ? tr('coachFeedbackMode')
                                : tr('coachImmersion'),
                            child: Container(
                              padding: const EdgeInsets.symmetric(
                                horizontal: 9,
                                vertical: 5,
                              ),
                              decoration: BoxDecoration(
                                color: _mode == 'feedback'
                                    ? c.skySoft
                                    : c.amberSoft,
                                borderRadius: BorderRadius.circular(999),
                                border: Border.all(
                                  color: (_mode == 'feedback'
                                          ? c.skyDeep
                                          : c.amberDeep)
                                      .withOpacity(0.22),
                                ),
                              ),
                              child: Text(
                                _mode == 'feedback'
                                    ? tr('coachFeedbackMode')
                                    : tr('coachImmersion'),
                                style: TextStyle(
                                  fontSize: 10,
                                  fontWeight: FontWeight.w800,
                                  color: _mode == 'feedback'
                                      ? c.skyDeep
                                      : c.amberDeep,
                                ),
                              ),
                            ),
                          ),
                        const SizedBox(width: 5),
                        CozyPressable(
                          onTap: _showEndSheet,
                          scaleTo: 0.94,
                          semanticLabel: tr('coachEnd'),
                          child: Container(
                            padding: const EdgeInsets.symmetric(
                              horizontal: 10,
                              vertical: 5,
                            ),
                            decoration: BoxDecoration(
                              color: c.card,
                              borderRadius: BorderRadius.circular(999),
                              border: Border.all(color: c.line),
                            ),
                            child: Text(
                              tr('coachEnd'),
                              style: TextStyle(
                                fontSize: 11.5,
                                fontWeight: FontWeight.w800,
                                color: c.ink,
                              ),
                            ),
                          ),
                        ),
                      ],
                    ),
                  ),
                  if (_listening || _transcribing)
                    Padding(
                      padding: const EdgeInsets.only(bottom: 4),
                      child: Container(
                        padding: const EdgeInsets.symmetric(
                          horizontal: 11,
                          vertical: 5,
                        ),
                        decoration: BoxDecoration(
                          color: c.accentSoft,
                          borderRadius: BorderRadius.circular(999),
                          border: Border.all(
                            color: c.accent.withOpacity(0.25),
                          ),
                        ),
                        child: Row(
                          mainAxisSize: MainAxisSize.min,
                          children: [
                            PulseDot(
                              color: c.accent,
                              reduceMotion: reduceMotion,
                            ),
                            const SizedBox(width: 6),
                            Text(
                              tr(_transcribing && !_listening
                                  ? 'coachTranscribing'
                                  : 'coachListening'),
                              style: TextStyle(
                                fontSize: 11,
                                fontWeight: FontWeight.w700,
                                color: c.accentDeep,
                              ),
                            ),
                          ],
                        ),
                      ),
                    ),
                  Expanded(
                    child: CozySwitcher(
                      duration: const Duration(milliseconds: 300),
                      fit: StackFit.expand,
                      child: _loading
                          ? const LoadingView(key: ValueKey('session-loading'))
                          : scenario == null
                              ? Center(
                                  key: const ValueKey('session-error'),
                                  child: Text(
                                    tr('coachLoadFailed'),
                                    style: TextStyle(color: c.inkMuted),
                                  ),
                                )
                              : ListView(
                                  key: const ValueKey('session-chat'),
                                  controller: _scrollController,
                                  padding:
                                      const EdgeInsets.fromLTRB(13, 4, 13, 16),
                                  children: [
                                    for (var i = 0; i < _history.length; i++)
                                      _message(
                                        i,
                                        lastCoachIndex,
                                        lastFeedbackIndex,
                                      ),
                                    if (_thinking)
                                      Padding(
                                        padding: const EdgeInsets.only(top: 8),
                                        child: Row(
                                          crossAxisAlignment:
                                              CrossAxisAlignment.start,
                                          children: [
                                            Padding(
                                              padding: const EdgeInsets.only(
                                                top: 2,
                                                right: 7,
                                              ),
                                              child: PersonaAvatar(
                                                name: scenario.persona.name,
                                                size: 28,
                                              ),
                                            ),
                                            Container(
                                              padding:
                                                  const EdgeInsets.symmetric(
                                                horizontal: 12,
                                                vertical: 10,
                                              ),
                                              decoration: BoxDecoration(
                                                color: c.card,
                                                borderRadius:
                                                    const BorderRadius.only(
                                                  topLeft: Radius.circular(18),
                                                  topRight: Radius.circular(18),
                                                  bottomLeft:
                                                      Radius.circular(5),
                                                  bottomRight:
                                                      Radius.circular(18),
                                                ),
                                                border: Border.all(
                                                  color: c.cardBorder,
                                                ),
                                                boxShadow: [
                                                  BoxShadow(
                                                    color: c.shadow.withOpacity(
                                                      c.shadowOpacity * 0.28,
                                                    ),
                                                    blurRadius: 10,
                                                    offset: const Offset(0, 4),
                                                  ),
                                                ],
                                              ),
                                              child: Row(
                                                mainAxisSize: MainAxisSize.min,
                                                children: [
                                                  PulseDot(
                                                    color: c.accent,
                                                    reduceMotion: reduceMotion,
                                                  ),
                                                  const SizedBox(width: 8),
                                                  Text(
                                                    tr('coachThinking'),
                                                    style: TextStyle(
                                                      fontSize: 12.5,
                                                      fontWeight:
                                                          FontWeight.w600,
                                                      color: c.inkMuted,
                                                    ),
                                                  ),
                                                ],
                                              ),
                                            ),
                                          ],
                                        ),
                                      ),
                                    if (_turnError != null)
                                      CozyNotice(
                                        tone: CozyTone.terra,
                                        icon: Icons.error_outline_rounded,
                                        title: tr('coachSessionError'),
                                        body: _turnError!,
                                        margin: const EdgeInsets.only(top: 10),
                                        action: Row(
                                          children: [
                                            CozyPressable(
                                              onTap: _sending
                                                  ? null
                                                  : () => _submit(
                                                        overrideText:
                                                            _pendingRetryText,
                                                      ),
                                              scaleTo: 0.94,
                                              semanticLabel: tr('coachRetry'),
                                              child: Container(
                                                padding:
                                                    const EdgeInsets.symmetric(
                                                  horizontal: 13,
                                                  vertical: 7,
                                                ),
                                                decoration: BoxDecoration(
                                                  color: c.accent,
                                                  borderRadius:
                                                      BorderRadius.circular(
                                                    999,
                                                  ),
                                                ),
                                                child: Text(
                                                  tr('coachRetry'),
                                                  style: TextStyle(
                                                    fontSize: 11.5,
                                                    fontWeight: FontWeight.w800,
                                                    color: c.ctaText,
                                                  ),
                                                ),
                                              ),
                                            ),
                                            const SizedBox(width: 6),
                                            CozyTextAction(
                                              label: tr('coachEditPending'),
                                              color: c.inkLight,
                                              onTap: () {
                                                setState(() {
                                                  _inputController.text =
                                                      _pendingRetryText;
                                                  _inputController.selection =
                                                      TextSelection
                                                          .fromPosition(
                                                    TextPosition(
                                                      offset: _inputController
                                                          .text.length,
                                                    ),
                                                  );
                                                  _pendingRetryText = '';
                                                  _turnError = null;
                                                });
                                              },
                                            ),
                                          ],
                                        ),
                                      ),
                                  ],
                                ),
                    ),
                  ),
                  if (scenario != null) _buildComposer(context),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }
}

class _SessionCircleButton extends StatelessWidget {
  const _SessionCircleButton({
    required this.icon,
    required this.background,
    required this.foreground,
    required this.onTap,
    required this.semanticLabel,
    this.borderColor,
    this.busy = false,
  });

  final IconData icon;
  final Color background;
  final Color foreground;
  final VoidCallback? onTap;
  final String semanticLabel;
  final Color? borderColor;
  final bool busy;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    return Opacity(
      opacity: onTap == null && !busy ? 0.45 : 1,
      child: CozyPressable(
        onTap: onTap,
        scaleTo: 0.92,
        semanticLabel: semanticLabel,
        child: Container(
          width: 44,
          height: 44,
          alignment: Alignment.center,
          decoration: BoxDecoration(
            color: background,
            shape: BoxShape.circle,
            border:
                borderColor == null ? null : Border.all(color: borderColor!),
            boxShadow: [
              BoxShadow(
                color: c.shadow.withOpacity(c.shadowOpacity * 0.28),
                blurRadius: 9,
                offset: const Offset(0, 3),
              ),
            ],
          ),
          child: busy
              ? SizedBox(
                  width: 16,
                  height: 16,
                  child: CircularProgressIndicator(
                    strokeWidth: 2,
                    color: foreground,
                  ),
                )
              : Icon(icon, size: 21, color: foreground),
        ),
      ),
    );
  }
}
