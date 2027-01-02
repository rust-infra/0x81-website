import type {
  CoachBetterPhrasing,
  CoachCorrection,
  CoachExpression,
  CoachFeedback,
  CoachQuotaStatus,
  CoachScenario,
  CoachSummaryResponse,
  CoachTurnRequest,
  CoachTurnResponse,
  InterviewProfileResponse,
  PodcastTranslationsRequest,
  PodcastTranslationsResponse,
  SyncedUserSettings,
} from './rehearse-types';

export interface WireExpression {
  text?: string;
  translation?: string;
}

export interface WireTurn {
  role?: string;
  content?: string;
}

export interface WirePersona {
  name?: string;
  role?: string;
  accent?: string | null;
  tone?: string;
}

export interface WireScenario {
  id?: string;
  source?: string;
  category?: string;
  language?: string;
  title?: string;
  description?: string;
  persona?: WirePersona;
  setting?: string;
  openingLine?: string;
  openingLineTranslation?: string;
  openingNextLines?: WireExpression[];
  dialogue?: WireTurn[];
  focusPoints?: string[];
  difficulty?: string;
  maxTurns?: number;
}

interface WireCorrection {
  original?: string;
  corrected?: string;
  explanationZh?: string;
}

interface WireBetterPhrasing {
  original?: string;
  natural?: string;
  noteZh?: string;
}

interface WireFeedback {
  corrections?: WireCorrection[];
  betterPhrasing?: WireBetterPhrasing | null;
  expressions?: WireExpression[];
}

export interface WireTurnResponse {
  reply?: string;
  replyTranslation?: string | null;
  mood?: string;
  turnIndex?: number;
  limitReached?: boolean;
  feedback?: WireFeedback | null;
  nextLines?: WireExpression[];
}

interface WireStats {
  turns?: number;
  userChars?: number;
  corrections?: number;
}

interface WireInterviewFeedback {
  starStructure?: string;
  quantifiedImpact?: string;
  weakSpots?: string[];
}

export interface WireSummaryResponse {
  overallZh?: string;
  overallEn?: string;
  strengths?: string[];
  improvements?: string[];
  expressions?: WireExpression[];
  stats?: WireStats;
  interviewFeedback?: WireInterviewFeedback | null;
}

export interface WireQuotaResponse {
  limit?: number;
  used?: number;
  remaining?: number | null;
  resetsAt?: string;
  enabled?: boolean;
  llmConfigured?: boolean;
}

interface WirePodcastTurn {
  speaker?: string;
  text?: string;
}

interface WirePodcastTranslation {
  turnIndex?: number;
  speaker?: string;
  sourceText?: string;
  translation?: string;
}

export interface WirePodcastTranslationsResponse {
  episodeId?: string;
  sourceHash?: string;
  translations?: WirePodcastTranslation[];
  cached?: boolean;
}

function fromWireExpression(value: WireExpression | null | undefined): CoachExpression {
  return {
    text: value?.text ?? '',
    translation: value?.translation ?? '',
  };
}

function toWireExpression(value: CoachExpression): WireExpression {
  return {
    text: value.text,
    translation: value.translation,
  };
}

function fromWireCorrection(value: WireCorrection): CoachCorrection {
  const correction: CoachCorrection = {
    original: value.original ?? '',
    corrected: value.corrected ?? '',
  };
  if (value.explanationZh) correction.explanation_zh = value.explanationZh;
  return correction;
}

function fromWireBetterPhrasing(
  value: WireBetterPhrasing | null | undefined
): CoachBetterPhrasing | null {
  if (!value) return null;
  const phrasing: CoachBetterPhrasing = {
    original: value.original ?? '',
    natural: value.natural ?? '',
  };
  if (value.noteZh) phrasing.note_zh = value.noteZh;
  return phrasing;
}

function fromWireFeedback(value: WireFeedback | null | undefined): CoachFeedback | null {
  if (!value) return null;
  return {
    corrections: (value.corrections ?? []).map(fromWireCorrection),
    better_phrasing: fromWireBetterPhrasing(value.betterPhrasing),
    expressions: (value.expressions ?? []).map(fromWireExpression),
  };
}

export function fromWireScenario(value: WireScenario): CoachScenario {
  const persona = value.persona ?? {};
  const scenario: CoachScenario = {
    id: value.id ?? '',
    source: (value.source ?? 'preset') as CoachScenario['source'],
    category: (value.category ?? 'daily') as CoachScenario['category'],
    language: (value.language ?? 'en-US') as CoachScenario['language'],
    title: value.title ?? '',
    description: value.description ?? '',
    persona: {
      name: persona.name ?? '',
      role: persona.role ?? '',
      accent: (persona.accent as CoachScenario['persona']['accent']) ?? null,
      tone: (persona.tone ?? 'friendly') as CoachScenario['persona']['tone'],
    },
    setting: (value.setting ?? 'meeting') as CoachScenario['setting'],
    opening_line: value.openingLine ?? '',
    opening_line_translation: value.openingLineTranslation ?? '',
    focus_points: value.focusPoints ?? [],
    difficulty: (value.difficulty ?? 'core') as CoachScenario['difficulty'],
    max_turns: value.maxTurns ?? 0,
  };
  if (value.openingNextLines && value.openingNextLines.length > 0) {
    scenario.opening_next_lines = value.openingNextLines.map(fromWireExpression);
  }
  if (value.dialogue && value.dialogue.length > 0) {
    scenario.dialogue = value.dialogue.map((turn) => ({
      role: turn.role === 'user' ? 'user' : 'coach',
      content: turn.content ?? '',
    }));
  }
  return scenario;
}

export function toWireScenario(value: CoachScenario): WireScenario {
  const scenario: WireScenario = {
    id: value.id,
    source: value.source,
    category: value.category,
    language: value.language,
    title: value.title,
    description: value.description,
    persona: {
      name: value.persona.name,
      role: value.persona.role,
      tone: value.persona.tone,
    },
    setting: value.setting,
    openingLine: value.opening_line,
    openingLineTranslation: value.opening_line_translation ?? '',
    focusPoints: value.focus_points ?? [],
    difficulty: value.difficulty,
    maxTurns: value.max_turns,
  };
  if (value.persona.accent) {
    scenario.persona = { ...scenario.persona, accent: value.persona.accent };
  }
  if (value.opening_next_lines && value.opening_next_lines.length > 0) {
    scenario.openingNextLines = value.opening_next_lines.map(toWireExpression);
  }
  if (value.dialogue && value.dialogue.length > 0) {
    scenario.dialogue = value.dialogue.map((turn) => ({
      role: turn.role,
      content: turn.content,
    }));
  }
  return scenario;
}

export function toWireTurnRequest(value: CoachTurnRequest): Record<string, unknown> {
  const request: Record<string, unknown> = {
    scenario: toWireScenario(value.scenario),
    history: (value.history ?? []).map((turn) => ({
      role: turn.role,
      content: turn.content,
    })),
    userText: value.user_text,
  };
  if (value.scenario_id !== undefined) request.scenarioId = value.scenario_id;
  if (value.mode !== undefined) request.mode = value.mode;
  if (value.completed_turns !== undefined) request.completedTurns = value.completed_turns;
  if (value.language !== undefined) request.language = value.language;
  if (value.material !== undefined) {
    request.material = { kind: value.material.kind, profile: value.material.profile };
  }
  if (value.scripted_reply !== undefined) request.scriptedReply = value.scripted_reply;
  return request;
}

export function fromWireTurnResponse(value: WireTurnResponse): CoachTurnResponse {
  return {
    reply: value.reply ?? '',
    reply_translation: value.replyTranslation ?? null,
    mood: (value.mood ?? 'neutral') as CoachTurnResponse['mood'],
    turn_index: value.turnIndex ?? 0,
    limit_reached: value.limitReached ?? false,
    feedback: fromWireFeedback(value.feedback),
    next_lines: (value.nextLines ?? []).map(fromWireExpression),
  };
}

export function toWireSummaryRequest(
  value: {
    scenario: CoachScenario;
    scenario_id?: string;
    history: CoachTurnRequest['history'];
    language?: string;
    material?: CoachTurnRequest['material'];
  }
): Record<string, unknown> {
  const request: Record<string, unknown> = {
    scenario: toWireScenario(value.scenario),
    history: (value.history ?? []).map((turn) => ({
      role: turn.role,
      content: turn.content,
    })),
  };
  if (value.scenario_id !== undefined) request.scenarioId = value.scenario_id;
  if (value.language !== undefined) request.language = value.language;
  if (value.material !== undefined) {
    request.material = { kind: value.material.kind, profile: value.material.profile };
  }
  return request;
}

export function fromWireSummaryResponse(value: WireSummaryResponse): CoachSummaryResponse {
  const stats = value.stats ?? {};
  const feedback = value.interviewFeedback;
  return {
    overall_zh: value.overallZh ?? '',
    overall_en: value.overallEn ?? '',
    strengths: value.strengths ?? [],
    improvements: value.improvements ?? [],
    expressions: (value.expressions ?? []).map(fromWireExpression),
    stats: {
      turns: stats.turns ?? 0,
      user_chars: stats.userChars ?? 0,
      corrections: stats.corrections ?? 0,
    },
    interview_feedback: feedback
      ? {
          star_structure: feedback.starStructure ?? '',
          quantified_impact: feedback.quantifiedImpact ?? '',
          weak_spots: feedback.weakSpots ?? [],
        }
      : null,
  };
}

export function fromWireQuota(value: WireQuotaResponse): CoachQuotaStatus {
  return {
    limit: value.limit ?? 0,
    used: value.used ?? 0,
    remaining: typeof value.remaining === 'number' ? value.remaining : null,
    resets_at: value.resetsAt ?? '',
    enabled: value.enabled ?? false,
    llm_configured: value.llmConfigured ?? false,
  };
}

export function toWirePodcastTranslationsRequest(
  value: PodcastTranslationsRequest
): Record<string, unknown> {
  return {
    episodeId: value.episode_id,
    sourceHash: value.source_hash,
    title: value.title ?? '',
    turns: (value.turns ?? []).map((turn: WirePodcastTurn) => ({
      speaker: turn.speaker ?? '',
      text: turn.text ?? '',
    })),
  };
}

export function fromWirePodcastTranslationsResponse(
  value: WirePodcastTranslationsResponse
): PodcastTranslationsResponse {
  return {
    episode_id: value.episodeId ?? '',
    source_hash: value.sourceHash ?? '',
    translations: (value.translations ?? []).map((item) => ({
      turn_index: item.turnIndex ?? 0,
      speaker: item.speaker ?? '',
      source_text: item.sourceText ?? '',
      translation: item.translation ?? '',
    })),
    cached: value.cached ?? false,
  };
}

export function parseSettingsJson(raw: unknown): SyncedUserSettings {
  if (typeof raw === 'string' && raw.trim()) {
    try {
      const parsed: unknown = JSON.parse(raw);
      if (parsed && typeof parsed === 'object' && !Array.isArray(parsed)) {
        return parsed as SyncedUserSettings;
      }
    } catch {
      // fall through to an empty settings document
    }
  }
  return {};
}

export function profileFromWire(
  fallbackKind: InterviewProfileResponse['kind'],
  value: { kind?: string; profile?: string }
): InterviewProfileResponse {
  return {
    kind: (value.kind || fallbackKind) as InterviewProfileResponse['kind'],
    profile: value.profile ?? '',
  };
}
