import 'package:flutter_test/flutter_test.dart';
import 'package:inkspeak_app/core/coach_logic.dart';
import 'package:inkspeak_app/core/models.dart';

CoachSessionTurn _turn(String role, String content) =>
    CoachSessionTurn(role: role, content: content);

void main() {
  test('matchNextLine requires exact normalized match', () {
    const lines = [CoachExpression(en: "I'm on it.", zh: '我来处理')];
    expect(matchNextLine('im on it', lines)?.en, "I'm on it.");
    expect(matchNextLine('Im on it now', lines), isNull);
  });

  test('filterNextLines removes duplicates and feedback echoes', () {
    const feedback = CoachFeedback(
      corrections: [
        CoachCorrection(original: 'I goes', corrected: 'I go'),
      ],
      betterPhrasing: null,
      expressions: [
        CoachExpression(en: 'I go home', zh: '我回家'),
      ],
    );
    final filtered = filterNextLines(
      const [
        CoachExpression(en: 'I go home', zh: '重复'),
        CoachExpression(en: 'Let me check.', zh: '我看看'),
        CoachExpression(en: 'Let me check', zh: '去重'),
        CoachExpression(en: 'Could you clarify?', zh: '你能澄清吗'),
      ],
      feedback,
      'Reply',
    );
    expect(filtered.map((e) => e.en).toList(), [
      'Let me check.',
      'Could you clarify?',
    ]);
  });

  test('restorableDraft enforces scenario, age and user turn', () {
    final now = DateTime(2026, 12, 25, 12).millisecondsSinceEpoch;
    final recent = CoachSessionDraft(
      scenarioId: 's1',
      history: [
        _turn('coach', 'Hello'),
        _turn('user', 'Hi there'),
      ],
      turnIndex: 1,
      mode: 'feedback',
      startedAt: now - 60000,
      savedAt: now - 1000,
    );
    expect(restorableDraft(recent, 's1', now), isNotNull);
    expect(restorableDraft(recent, 's2', now), isNull);
    final stale = CoachSessionDraft(
      scenarioId: 's1',
      history: recent.history,
      turnIndex: 1,
      mode: 'feedback',
      startedAt: now - 72000000,
      savedAt: now - 72000000,
    );
    expect(restorableDraft(stale, 's1', now), isNull);
  });

  test('CoachTurnFlow.submit plans the request and optimistic history', () {
    final history = [
      _turn('coach', 'Hello'),
      const CoachSessionTurn(
        role: 'coach',
        content: 'How is work?',
        nextLines: [
          CoachExpression(en: "I'm on it.", zh: '我来处理'),
        ],
      ),
    ];
    final plan = CoachTurnFlow.submit(history, 'im on it', userTurnId: 'u1');
    expect(plan.matchedSuggestion?.en, "I'm on it.");
    expect(plan.userTurn.id, 'u1');
    expect(plan.userTurn.matchedSuggestion?.zh, '我来处理');
    expect(plan.nextHistory.last.id, 'u1');
    expect(plan.nextHistory.length, history.length + 1);
    expect(plan.requestHistory.map((t) => t.role).toList(), ['coach', 'coach']);
  });

  test(
      'CoachTurnFlow.applyReply applies feedback, filters next lines and '
      'updates the limit', () {
    final history = [_turn('coach', 'Hello')];
    final plan = CoachTurnFlow.submit(history, 'Hi', userTurnId: 'u1');
    const response = CoachTurnResponse(
      reply: 'Great.',
      replyZh: null,
      mood: 'neutral',
      turnIndex: 2,
      limitReached: false,
      feedback: CoachFeedback(
        corrections: [
          CoachCorrection(original: 'Hi', corrected: 'Hello'),
        ],
        betterPhrasing: null,
        expressions: [
          CoachExpression(en: 'I go home', zh: '我回家'),
        ],
      ),
      nextLines: [
        CoachExpression(en: 'I go home', zh: '重复'),
        CoachExpression(en: 'Let me check.', zh: '我看看'),
        CoachExpression(en: 'Let me check', zh: '去重'),
        CoachExpression(en: 'Could you clarify?', zh: '你能澄清吗'),
      ],
    );

    final result = CoachTurnFlow.applyReply(
      plan,
      response,
      mode: 'feedback',
      maxTurns: 3,
      replyId: 'r1',
    );
    expect(result.feedback, isNotNull);
    expect(result.nextLines.map((e) => e.en).toList(),
        ['Let me check.', 'Could you clarify?']);
    expect(result.history.last.id, 'r1');
    expect(result.history.last.nextLines?.length, 2);
    expect(result.history.firstWhere((t) => t.id == 'u1').feedback, isNotNull);
    expect(result.history.last.role, 'coach');
    expect(result.turnIndex, 2);
    expect(result.limitReached, isFalse);

    final limited = CoachTurnFlow.applyReply(
      plan,
      response,
      mode: 'feedback',
      maxTurns: 2,
      replyId: 'r2',
    );
    expect(limited.limitReached, isTrue);
  });

  test('CoachTurnFlow.applyReply drops feedback in immersion mode', () {
    final plan = CoachTurnFlow.submit([_turn('coach', 'Hello')], 'Hi');
    const response = CoachTurnResponse(
      reply: 'Reply',
      replyZh: null,
      mood: 'neutral',
      turnIndex: 1,
      limitReached: false,
      feedback: CoachFeedback(
        corrections: [],
        betterPhrasing: null,
        expressions: [],
      ),
      nextLines: [
        CoachExpression(en: 'Sure.', zh: '当然'),
      ],
    );
    final result = CoachTurnFlow.applyReply(
      plan,
      response,
      mode: 'immersion',
      maxTurns: 5,
      replyId: 'r1',
    );
    expect(result.feedback, isNull);
    expect(
      result.history[result.history.length - 2].feedback,
      isNull,
    );
    expect(result.nextLines.single.en, 'Sure.');
  });

  test('CoachTurnFlow.openingHistory seeds the coach opening line', () {
    const scenario = CoachScenario(
      id: 's1',
      source: 'preset',
      category: 'daily',
      title: 'T',
      description: 'D',
      persona: CoachPersona(
        name: 'Sam',
        role: 'SRE',
        locale: 'en-US',
        tone: 'friendly',
      ),
      setting: 'meeting',
      openingLine: 'Hello there',
      openingLineZh: '你好',
      openingNextLines: [
        CoachExpression(en: 'Opening suggestion', zh: '开场建议'),
      ],
      focusPoints: [],
      difficulty: 'core',
      maxTurns: 5,
    );
    final open = CoachTurnFlow.openingHistory(scenario, id: 'o1');
    expect(open, hasLength(1));
    expect(open.single.id, 'o1');
    expect(open.single.role, 'coach');
    expect(open.single.content, 'Hello there');
    expect(open.single.contentZh, '你好');
    expect(open.single.nextLines?.single.en, 'Opening suggestion');
  });

  test('CoachDraft.build derives pending text and skips empty sessions', () {
    expect(
      CoachDraft.build(
        scenarioId: 's1',
        history: [_turn('coach', 'Hello')],
        pendingRetryText: '',
        turnIndex: 0,
        mode: 'feedback',
        startedAt: 1,
        savedAt: 2,
      ),
      isNull,
    );
    final draft = CoachDraft.build(
      scenarioId: 's1',
      history: [_turn('coach', 'Hello'), _turn('user', 'Hi there')],
      pendingRetryText: '',
      turnIndex: 1,
      mode: 'feedback',
      startedAt: 1,
      savedAt: 2,
    );
    expect(draft, isNotNull);
    expect(draft!.pendingText, 'Hi there');
    expect(draft.history.length, 2);

    final retry = CoachDraft.build(
      scenarioId: 's1',
      history: [_turn('coach', 'Hello')],
      pendingRetryText: '  retry text ',
      turnIndex: 0,
      mode: 'immersion',
      startedAt: 1,
      savedAt: 2,
    );
    expect(retry!.pendingText, 'retry text');
    expect(retry.mode, 'immersion');

    final restored = CoachDraft.restorable(draft, 's1', 2 + 1000);
    expect(restored, isNotNull);
  });

  test('validateCoachScenario clamps max turns for valid input', () {
    const scenario = CoachScenario(
      id: 'custom_1',
      source: 'custom',
      category: 'engineering',
      title: 'Test',
      description: 'Description',
      persona: CoachPersona(
        name: 'Sam',
        role: 'SRE',
        locale: 'en-US',
        tone: 'friendly',
      ),
      setting: 'meeting',
      openingLine: 'Hello',
      focusPoints: ['Clarity'],
      difficulty: 'core',
      maxTurns: 99,
    );
    final result = validateCoachScenario(scenario);
    expect(result.ok, isTrue);
    expect(result.scenario!.maxTurns, 20);
  });

  test('AI Coach scenarios normalize every accent to en-US', () {
    final parsed = CoachScenario.fromJson({
      'id': 'cross_timezone_handoff',
      'source': 'preset',
      'category': 'engineering',
      'title': 'Cross-timezone Handoff',
      'description': 'Hand off context',
      'persona': {
        'name': 'Emma',
        'role': 'Teammate',
        'locale': 'en-AU',
        'tone': 'friendly',
      },
      'setting': 'meeting',
      'opening_line': 'Hey, can you give me the handoff?',
      'focus_points': ['Give context first'],
      'difficulty': 'core',
      'max_turns': 10,
    });
    expect(parsed.persona.locale, 'en-US');
    expect(parsed.toJson()['persona'], containsPair('locale', 'en-US'));

    for (final id in ['cross_timezone_handoff', 'growth_1on1']) {
      expect(scenarioFromTemplate(id, 'zh')!.persona.locale, 'en-US');
      expect(scenarioFromTemplate(id, 'en')!.persona.locale, 'en-US');
    }
  });

  test('CoachPrefs normalizes legacy accent preference to en-US', () {
    final prefs = CoachPrefs.fromJson({
      'accent_preference': 'en-GB',
      'auto_play': false,
    });
    expect(prefs.accentPreference, 'en-US');
    expect(prefs.copyWith(coachVoice: 'female').accentPreference, 'en-US');
  });
}
