import test from 'node:test';
import assert from 'node:assert/strict';
import {
  deterministicHistoryId,
  resolveScenarioTitle,
  summaryRecordFromSession,
} from './rehearse-history';
import { createRehearseStorage } from './rehearse-storage';
import type { CoachSummaryResponse } from './rehearse-types';

const summary: CoachSummaryResponse = {
  overall_zh: '表达清楚',
  overall_en: 'Clear',
  strengths: ['impact'],
  improvements: [],
  expressions: [],
  stats: { turns: 3, user_chars: 30, corrections: 1 },
};

test('history record stores only the structured summary', () => {
  const record = summaryRecordFromSession(
    {
      scenarioId: 's1',
      scenarioTitle: 'Incident sync',
      durationSeconds: 120,
      startedAt: 1_700_000_000_000,
      rawText: 'Call me at 13800138000',
      imageUri: 'file:///secret.jpg',
    },
    summary
  );
  const json = JSON.stringify(record);
  assert.equal(json.includes('13800138000'), false);
  assert.equal(json.includes('secret.jpg'), false);
  assert.equal(record.summary.stats.turns, 3);
});

test('resolves stored history titles in the current language', () => {
  const title = resolveScenarioTitle(
    'standup_update',
    '每日站会 · 进度同步',
    [
      {
        id: 'standup_update',
        source: 'preset',
        category: 'daily',
        language: 'en-US',
        title: 'Daily Standup',
        description: '',
        persona: { name: 'Alex', role: 'Tech Lead', accent: null, tone: 'friendly' },
        setting: 'meeting',
        opening_line: '',
        focus_points: [],
        difficulty: 'core',
        max_turns: 10,
      },
    ]
  );
  assert.equal(title, 'Daily Standup');
});

test('deterministicHistoryId makes summary auto-save idempotent across retries and re-saves', async () => {
  const id = deterministicHistoryId('standup_update', 1_700_000_000_000);
  assert.equal(id, 'history_standup_update_1700000000000');
  assert.equal(deterministicHistoryId('standup_update', 1_700_000_000_000.9), id);

  const data = new Map<string, string>();
  const storage = createRehearseStorage({
    getItem: async (key) => data.get(key) ?? null,
    setItem: async (key, value) => {
      data.set(key, value);
    },
    removeItem: async (key) => {
      data.delete(key);
    },
  });

  const first = summaryRecordFromSession(
    {
      scenarioId: 'standup_update',
      scenarioTitle: 'Daily Standup',
      durationSeconds: 95,
      startedAt: 1_700_000_000_000,
    },
    summary,
    id
  );
  const second = summaryRecordFromSession(
    {
      scenarioId: 'standup_update',
      scenarioTitle: '每日站会',
      durationSeconds: 95,
      startedAt: 1_700_000_000_000,
    },
    summary,
    id
  );

  await storage.saveRehearseHistory(first);
  await storage.saveRehearseHistory(second);
  const records = await storage.loadRehearseHistory();
  assert.equal(records.length, 1);
  assert.equal(records[0]?.id, id);
  assert.equal(records[0]?.scenarioTitle, '每日站会');
});
