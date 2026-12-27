import 'models.dart';

String newTurnId() =>
    '${DateTime.now().microsecondsSinceEpoch}_${DateTime.now().hashCode.toRadixString(36)}';

String _normalizeSuggestedText(String value) =>
    value.toLowerCase().replaceAll(RegExp(r'[^a-z0-9]+'), '');

const int kMaxHistoryTurns = 40;
const int kMaxHistoryChars = 12000;
const int kDraftMaxAgeMs = 12 * 60 * 60 * 1000;

List<CoachTurn> wireHistory(List<CoachSessionTurn> history) => history
    .map((turn) => CoachTurn(role: turn.role, content: turn.content))
    .toList();

List<CoachTurn> prepareHistoryForTurn(
  List<CoachTurn> history,
  String userText,
) {
  const maxReplyChars = 240;
  final charBudget = (kMaxHistoryChars - userText.length - maxReplyChars)
      .clamp(0, kMaxHistoryChars);
  return _trimNewest(history, 38, charBudget);
}

List<CoachTurn> _trimNewest(
  List<CoachTurn> history,
  int maxTurns,
  int maxChars,
) {
  final candidates = history.length > maxTurns
      ? history.sublist(history.length - maxTurns)
      : history;
  final kept = <CoachTurn>[];
  var total = 0;
  for (var i = candidates.length - 1; i >= 0; i--) {
    final candidate = candidates[i];
    final size = candidate.content.length;
    if (kept.isNotEmpty && total + size > maxChars) break;
    kept.add(candidate);
    total += size;
  }
  return kept.reversed.toList();
}

List<CoachSessionTurn> appendHistory(
  List<CoachSessionTurn> history,
  CoachSessionTurn turn, {
  int maxTurns = kMaxHistoryTurns,
  int maxChars = kMaxHistoryChars,
}) {
  final candidates = <CoachSessionTurn>[...history, turn];
  final sliced = candidates.length > maxTurns
      ? candidates.sublist(candidates.length - maxTurns)
      : candidates;
  final kept = <CoachSessionTurn>[];
  var total = 0;
  for (var i = sliced.length - 1; i >= 0; i--) {
    final candidate = sliced[i];
    final size = candidate.content.length;
    if (kept.isNotEmpty && total + size > maxChars) break;
    kept.add(candidate);
    total += size;
  }
  return kept.reversed.toList();
}

bool hasUserTurn(List<CoachSessionTurn> history) =>
    history.any((turn) => turn.role == 'user');

CoachExpression? matchNextLine(String spokenText, List<CoachExpression> lines) {
  final spoken = _normalizeSuggestedText(spokenText);
  if (spoken.isEmpty) return null;
  for (final line in lines) {
    if (_normalizeSuggestedText(line.en) == spoken) return line;
  }
  return null;
}

List<CoachExpression> latestNextLines(List<CoachSessionTurn> history) {
  for (var i = history.length - 1; i >= 0; i--) {
    final turn = history[i];
    if (turn.role != 'coach') continue;
    return turn.nextLines ?? const [];
  }
  return const [];
}

int latestFeedbackTurnIndex(List<CoachSessionTurn> history) {
  for (var i = history.length - 1; i >= 0; i--) {
    final turn = history[i];
    if (turn.role != 'user') continue;
    return turn.feedback != null ? i : -1;
  }
  return -1;
}

List<String> _feedbackBlockedTexts(CoachFeedback? feedback) {
  if (feedback == null) return const [];
  final blocked = <String>[
    ...feedback.expressions.map((e) => e.en),
    ...feedback.corrections.expand((c) => [c.original, c.corrected]),
    if (feedback.betterPhrasing != null) ...[
      feedback.betterPhrasing!.original,
      feedback.betterPhrasing!.natural,
    ],
  ];
  return blocked.where((value) => value.trim().isNotEmpty).toList();
}

List<CoachExpression> filterNextLines(
  List<CoachExpression> lines,
  CoachFeedback? feedback,
  String? reply,
) {
  final blocked = <String>{
    for (final text in [..._feedbackBlockedTexts(feedback), reply ?? ''])
      if (_normalizeSuggestedText(text).isNotEmpty)
        _normalizeSuggestedText(text),
  };
  final seen = <String>{};
  final out = <CoachExpression>[];
  for (final line in lines) {
    final en = line.en.trim();
    final zh = line.zh.trim();
    final normalized = _normalizeSuggestedText(en);
    if (en.isEmpty ||
        normalized.isEmpty ||
        blocked.contains(normalized) ||
        seen.contains(normalized)) {
      continue;
    }
    seen.add(normalized);
    out.add(CoachExpression(en: en, zh: zh));
    if (out.length == 2) break;
  }
  return out;
}

bool turnLimitReached(int turnIndex, int maxTurns) => turnIndex >= maxTurns;

CoachSessionDraft? restorableDraft(
  CoachSessionDraft? draft,
  String? scenarioId,
  int now, {
  int maxAgeMs = kDraftMaxAgeMs,
}) {
  if (draft == null || scenarioId == null) return null;
  if (draft.scenarioId != scenarioId) return null;
  if (!hasUserTurn(draft.history) &&
      (draft.pendingText == null || draft.pendingText!.trim().isEmpty)) {
    return null;
  }
  if (draft.mode != 'feedback' && draft.mode != 'immersion') return null;
  if (draft.turnIndex < 0 || draft.startedAt <= 0) return null;
  if (now - draft.savedAt > maxAgeMs) return null;
  if (draft.history.any((turn) =>
      (turn.role != 'coach' && turn.role != 'user') || turn.content.isEmpty)) {
    return null;
  }
  final history = [...draft.history];
  final pendingParts = <String>[];
  while (history.isNotEmpty && history.last.role == 'user') {
    final pending = history.removeLast();
    if (pending.content.trim().isNotEmpty) {
      pendingParts.insert(0, pending.content.trim());
    }
  }
  final pendingText =
      pendingParts.isNotEmpty ? pendingParts.last : draft.pendingText?.trim();
  if (history.isEmpty && (pendingText == null || pendingText.isEmpty)) {
    return null;
  }
  return CoachSessionDraft(
    scenarioId: draft.scenarioId,
    history: history,
    pendingText: pendingText,
    turnIndex: draft.turnIndex,
    mode: draft.mode,
    startedAt: draft.startedAt,
    savedAt: draft.savedAt,
  );
}

/// Pure plan for one user→coach exchange: the trimmed request history, the
/// pending user turn (tagged with any matched suggestion), and the optimistic
/// history shown while the network call is in flight.
class CoachTurnPlan {
  const CoachTurnPlan({
    required this.requestHistory,
    required this.userTurn,
    required this.nextHistory,
    required this.matchedSuggestion,
  });

  final List<CoachTurn> requestHistory;
  final CoachSessionTurn userTurn;
  final List<CoachSessionTurn> nextHistory;
  final CoachExpression? matchedSuggestion;
}

/// Pure result of applying a coach reply to a [CoachTurnPlan].
class CoachTurnResult {
  const CoachTurnResult({
    required this.history,
    required this.feedback,
    required this.nextLines,
    required this.turnIndex,
    required this.limitReached,
  });

  final List<CoachSessionTurn> history;
  final CoachFeedback? feedback;
  final List<CoachExpression> nextLines;
  final int turnIndex;
  final bool limitReached;
}

/// Deep module for the coach conversation state machine: every ordering
/// constraint of a turn (match suggestion → trim history → append user turn →
/// tag feedback → filter next lines → append reply) lives here so the screen
/// only collects input and renders results.
class CoachTurnFlow {
  CoachTurnFlow._();

  /// History for a brand-new session: the scenario's opening line.
  static List<CoachSessionTurn> openingHistory(
    CoachScenario scenario, {
    String? id,
  }) =>
      [
        CoachSessionTurn(
          id: id ?? newTurnId(),
          role: 'coach',
          content: scenario.openingLine,
          contentZh: scenario.openingLineZh,
          nextLines: scenario.openingNextLines ?? const [],
        ),
      ];

  static CoachTurnPlan submit(
    List<CoachSessionTurn> history,
    String text, {
    String? userTurnId,
  }) {
    final matched = matchNextLine(text, latestNextLines(history));
    final requestHistory = prepareHistoryForTurn(wireHistory(history), text);
    final userTurn = CoachSessionTurn(
      id: userTurnId ?? newTurnId(),
      role: 'user',
      content: text,
      matchedSuggestion: matched,
    );
    final nextHistory = appendHistory(
      requestHistory
          .map((turn) =>
              CoachSessionTurn(role: turn.role, content: turn.content))
          .toList(),
      userTurn,
    );
    return CoachTurnPlan(
      requestHistory: requestHistory,
      userTurn: userTurn,
      nextHistory: nextHistory,
      matchedSuggestion: matched,
    );
  }

  static CoachTurnResult applyReply(
    CoachTurnPlan plan,
    CoachTurnResponse response, {
    required String mode,
    required int maxTurns,
    String? replyId,
  }) {
    final feedback = mode == 'immersion' ? null : response.feedback;
    final nextLines = filterNextLines(
      response.nextLines,
      feedback,
      response.reply,
    );
    final tagged = [...plan.nextHistory];
    if (tagged.isNotEmpty) {
      final last = tagged.last;
      tagged[tagged.length - 1] = CoachSessionTurn(
        id: last.id,
        role: last.role,
        content: last.content,
        matchedSuggestion: last.matchedSuggestion,
        feedback: feedback,
        contentZh: last.contentZh,
        nextLines: last.nextLines,
      );
    }
    final history = appendHistory(
      tagged,
      CoachSessionTurn(
        id: replyId ?? newTurnId(),
        role: 'coach',
        content: response.reply,
        contentZh: response.replyZh,
        nextLines: nextLines,
      ),
    );
    return CoachTurnResult(
      history: history,
      feedback: feedback,
      nextLines: nextLines,
      turnIndex: response.turnIndex,
      limitReached: response.limitReached ||
          turnLimitReached(response.turnIndex, maxTurns),
    );
  }
}

/// Single serializer/validator for the resumable session draft. Both
/// persistence and restoration go through here so the draft invariants
/// (pending text, trailing user turn, retention window) are defined once.
class CoachDraft {
  CoachDraft._();

  static CoachSessionDraft? build({
    required String scenarioId,
    required List<CoachSessionTurn> history,
    required String pendingRetryText,
    required int turnIndex,
    required String mode,
    required int startedAt,
    required int savedAt,
  }) {
    final trailing = history.isNotEmpty ? history.last : null;
    final pending = pendingRetryText.trim().isNotEmpty
        ? pendingRetryText.trim()
        : (trailing != null && trailing.role == 'user' ? trailing.content : '');
    if (!hasUserTurn(history) && pending.isEmpty) return null;
    return CoachSessionDraft(
      scenarioId: scenarioId,
      history: history,
      pendingText: pending.isEmpty ? null : pending,
      turnIndex: turnIndex,
      mode: mode,
      startedAt: startedAt,
      savedAt: savedAt,
    );
  }

  static CoachSessionDraft? restorable(
    CoachSessionDraft? draft,
    String? scenarioId,
    int now, {
    int maxAgeMs = kDraftMaxAgeMs,
  }) =>
      restorableDraft(draft, scenarioId, now, maxAgeMs: maxAgeMs);
}

CoachHistoryRecord summaryRecordFromSession({
  required String scenarioId,
  required String scenarioTitle,
  required int durationSeconds,
  required int startedAt,
  required CoachSummaryResponse summary,
}) {
  final now = DateTime.now();
  return CoachHistoryRecord(
    id: 'history_${startedAt}_${DateTime.now().microsecondsSinceEpoch.toRadixString(36)}',
    scenarioId: scenarioId,
    scenarioTitle: scenarioTitle,
    summary: summary,
    durationSeconds: durationSeconds,
    createdAt: DateTime.fromMillisecondsSinceEpoch(startedAt).toIso8601String(),
    updatedAt: now.toIso8601String(),
  );
}

String resolveScenarioTitle(
  String scenarioId,
  String storedTitle,
  List<CoachScenario> scenarios,
) {
  for (final scenario in scenarios) {
    if (scenario.id == scenarioId) return scenario.title;
  }
  return storedTitle;
}

class CoachScenarioGroup {
  const CoachScenarioGroup({required this.category, required this.items});

  final String category;
  final List<CoachScenario> items;
}

List<CoachScenarioGroup> groupScenarios(List<CoachScenario> scenarios) {
  const order = ['daily', 'engineering', 'high_stakes'];
  final groups = <CoachScenarioGroup>[];
  for (final category in order) {
    final items = scenarios.where((s) => s.category == category).toList();
    if (items.isNotEmpty) {
      groups.add(CoachScenarioGroup(category: category, items: items));
    }
  }
  return groups;
}

class CoachStartCheck {
  const CoachStartCheck.ok()
      : ok = true,
        reason = null;
  const CoachStartCheck.fail(this.reason) : ok = false;

  final bool ok;
  final String? reason;
}

CoachStartCheck canStartCoach(CoachQuotaStatus? quota) {
  if (quota == null) return const CoachStartCheck.fail('llm');
  if (!quota.llmConfigured) return const CoachStartCheck.fail('llm');
  if (quota.enabled && quota.remaining != null && quota.remaining! <= 0) {
    return const CoachStartCheck.fail('quota');
  }
  return const CoachStartCheck.ok();
}

class CoachScenarioValidation {
  const CoachScenarioValidation({this.scenario, this.errors = const {}});

  final CoachScenario? scenario;
  final Map<String, String> errors;

  bool get ok => scenario != null;
}

CoachScenarioValidation validateCoachScenario(CoachScenario input) {
  final errors = <String, String>{};
  const categories = ['daily', 'engineering', 'high_stakes'];
  const locales = ['en-US', 'en-GB', 'en-IN', 'en-AU', 'zh-CN'];
  const tones = ['friendly', 'neutral', 'direct', 'challenging'];
  const settings = ['meeting', 'one_on_one', 'coffee_chat', 'phone_call'];
  const difficulties = ['easy', 'core', 'challenge'];

  if (input.title.trim().isEmpty || input.title.length > 60) {
    errors['title'] = 'title';
  }
  if (input.description.trim().isEmpty || input.description.length > 200) {
    errors['description'] = 'description';
  }
  if (input.persona.name.trim().isEmpty || input.persona.name.length > 30) {
    errors['name'] = 'name';
  }
  if (input.persona.role.trim().isEmpty || input.persona.role.length > 60) {
    errors['role'] = 'role';
  }
  if (input.openingLine.trim().isEmpty || input.openingLine.length > 200) {
    errors['opening_line'] = 'opening_line';
  }
  if (input.focusPoints.length > 5 ||
      input.focusPoints.any((point) => point.length > 40)) {
    errors['focus_points'] = 'focus_points';
  }
  if (!categories.contains(input.category)) errors['category'] = 'category';
  if (!locales.contains(input.persona.locale)) errors['locale'] = 'locale';
  if (!tones.contains(input.persona.tone)) errors['tone'] = 'tone';
  if (!settings.contains(input.setting)) errors['setting'] = 'setting';
  if (!difficulties.contains(input.difficulty)) {
    errors['difficulty'] = 'difficulty';
  }
  if (errors.isNotEmpty) return CoachScenarioValidation(errors: errors);
  return CoachScenarioValidation(
    scenario: input.copyWith(
      source: 'custom',
      maxTurns: input.maxTurns.clamp(3, 20),
    ),
  );
}

CoachScenario? scenarioFromTemplate(String id, String lang) {
  final source = lang == 'en' ? templatesEn : templatesZh;
  for (final template in source) {
    if (template.id == id) {
      return CoachScenario(
        id: template.id,
        source: template.source,
        category: template.category,
        title: template.title,
        description: template.description,
        persona: template.persona,
        setting: template.setting,
        openingLine: template.openingLine,
        openingLineZh: template.openingLineZh,
        focusPoints: [...template.focusPoints],
        difficulty: template.difficulty,
        maxTurns: template.maxTurns,
      );
    }
  }
  return null;
}

const templatesZh = <CoachScenario>[
  CoachScenario(
    id: 'incident_sync',
    source: 'custom',
    category: 'high_stakes',
    title: '线上故障同步',
    description: '向上级和美国同事同步影响、进展与下一步',
    persona: CoachPersona(
      name: 'Sam',
      role: 'SRE',
      locale: 'en-US',
      tone: 'direct',
    ),
    setting: 'meeting',
    openingLine: 'What do you know about the incident so far?',
    openingLineZh: '目前这个故障你了解到什么程度了？',
    focusPoints: ['先说影响', '区分已知未知', '给出更新节奏'],
    difficulty: 'challenge',
    maxTurns: 12,
  ),
  CoachScenario(
    id: 'scope_deadline',
    source: 'custom',
    category: 'high_stakes',
    title: '需求与排期',
    description: '谈范围、优先级和不合理的 deadline',
    persona: CoachPersona(
      name: 'Jordan',
      role: 'Product Manager',
      locale: 'en-US',
      tone: 'neutral',
    ),
    setting: 'meeting',
    openingLine: 'Can we commit to this date?',
    openingLineZh: '这个日期我们能定下来吗？',
    focusPoints: ['说明取舍', '提出选项', '确认优先级'],
    difficulty: 'challenge',
    maxTurns: 12,
  ),
  CoachScenario(
    id: 'cross_timezone_handoff',
    source: 'custom',
    category: 'engineering',
    title: '跨时区交接',
    description: '把背景、当前状态和下一步交接给不同时区的同事',
    persona: CoachPersona(
      name: 'Emma',
      role: 'Teammate',
      locale: 'en-AU',
      tone: 'friendly',
    ),
    setting: 'meeting',
    openingLine: 'Hey, can you give me the handoff?',
    openingLineZh: '嘿，能把交接内容给我吗？',
    focusPoints: ['先给背景', '说清当前状态', '留下明确问题'],
    difficulty: 'core',
    maxTurns: 10,
  ),
  CoachScenario(
    id: 'growth_1on1',
    source: 'custom',
    category: 'daily',
    title: '主管 1:1 · 成长诉求',
    description: '和主管谈 workload、反馈和发展机会',
    persona: CoachPersona(
      name: 'Morgan',
      role: 'Engineering Manager',
      locale: 'en-GB',
      tone: 'friendly',
    ),
    setting: 'one_on_one',
    openingLine: 'How are things going lately?',
    openingLineZh: '最近过得怎么样？',
    focusPoints: ['表达现状', '给具体例子', '提出诉求'],
    difficulty: 'core',
    maxTurns: 10,
  ),
];

const templatesEn = <CoachScenario>[
  CoachScenario(
    id: 'incident_sync',
    source: 'custom',
    category: 'high_stakes',
    title: 'Incident Update',
    description:
        'Brief leadership and US teammates on impact, progress and next steps',
    persona: CoachPersona(
      name: 'Sam',
      role: 'SRE',
      locale: 'en-US',
      tone: 'direct',
    ),
    setting: 'meeting',
    openingLine: 'What do you know about the incident so far?',
    openingLineZh: '目前这个故障你了解到什么程度了？',
    focusPoints: [
      'Lead with impact',
      'Separate knowns and unknowns',
      'Set an update cadence'
    ],
    difficulty: 'challenge',
    maxTurns: 12,
  ),
  CoachScenario(
    id: 'scope_deadline',
    source: 'custom',
    category: 'high_stakes',
    title: 'Scope & Deadline',
    description: 'Discuss scope, priority and an unrealistic deadline',
    persona: CoachPersona(
      name: 'Jordan',
      role: 'Product Manager',
      locale: 'en-US',
      tone: 'neutral',
    ),
    setting: 'meeting',
    openingLine: 'Can we commit to this date?',
    openingLineZh: '这个日期我们能定下来吗？',
    focusPoints: ['Explain trade-offs', 'Offer options', 'Confirm priority'],
    difficulty: 'challenge',
    maxTurns: 12,
  ),
  CoachScenario(
    id: 'cross_timezone_handoff',
    source: 'custom',
    category: 'engineering',
    title: 'Cross-timezone Handoff',
    description:
        'Hand off context, current state and next steps across time zones',
    persona: CoachPersona(
      name: 'Emma',
      role: 'Teammate',
      locale: 'en-AU',
      tone: 'friendly',
    ),
    setting: 'meeting',
    openingLine: 'Hey, can you give me the handoff?',
    openingLineZh: '嘿，能把交接内容给我吗？',
    focusPoints: [
      'Give context first',
      'State the current status',
      'Leave a clear question'
    ],
    difficulty: 'core',
    maxTurns: 10,
  ),
  CoachScenario(
    id: 'growth_1on1',
    source: 'custom',
    category: 'daily',
    title: 'Manager 1:1 · Growth',
    description: 'Discuss workload, feedback and growth with your manager',
    persona: CoachPersona(
      name: 'Morgan',
      role: 'Engineering Manager',
      locale: 'en-GB',
      tone: 'friendly',
    ),
    setting: 'one_on_one',
    openingLine: 'How are things going lately?',
    openingLineZh: '最近过得怎么样？',
    focusPoints: [
      'Describe the current state',
      'Give a concrete example',
      'Make a clear request'
    ],
    difficulty: 'core',
    maxTurns: 10,
  ),
];
