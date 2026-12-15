import type { CoachHistoryRecord, CoachScenario, CoachSummaryResponse } from './rehearse-types';

/**
 * 同一场演练（scenarioId + startedAt）使用确定性记录 id：
 * 复盘页自动落盘、切换界面语言重渲染、或用户删掉又重新保存时都幂等更新同一条，不会重复堆叠。
 */
export function deterministicHistoryId(scenarioId: string, startedAt: number): string {
  const safeId = (scenarioId || 'unknown').trim() || 'unknown';
  const safeStarted =
    Number.isFinite(startedAt) && startedAt > 0 ? Math.trunc(startedAt) : Date.now();
  return `history_${safeId}_${safeStarted}`;
}

export function summaryRecordFromSession(
  session: {
    scenarioId: string;
    scenarioTitle: string;
    durationSeconds: number;
    startedAt: number;
    rawText?: string;
    imageUri?: string;
    documentUri?: string;
    [key: string]: unknown;
  },
  summary: CoachSummaryResponse,
  id = `history_${session.startedAt}_${Math.random().toString(36).slice(2, 8)}`
): CoachHistoryRecord {
  const createdAt = new Date(session.startedAt).toISOString();
  return {
    id,
    scenarioId: session.scenarioId,
    scenarioTitle: session.scenarioTitle,
    summary,
    durationSeconds: session.durationSeconds,
    createdAt,
    updatedAt: new Date().toISOString(),
  };
}

export function resolveScenarioTitle(
  scenarioId: string,
  storedTitle: string,
  scenarios: CoachScenario[]
): string {
  return scenarios.find((scenario) => scenario.id === scenarioId)?.title ?? storedTitle;
}
