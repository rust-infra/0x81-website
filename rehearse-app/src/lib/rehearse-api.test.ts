import test from 'node:test';
import assert from 'node:assert/strict';
import type { ApiRequest, MicroRequest, MicroRequestOptions } from './api-client';
import { createCoachApi, rehearsalListLanguage } from './rehearse-api';
import type { CoachScenario } from './rehearse-types';

const scenario: CoachScenario = {
  id: 'standup_update',
  source: 'preset',
  category: 'daily',
  language: 'en-US',
  title: 'Daily Standup',
  description: 'Progress',
  persona: { name: 'Alex', role: 'Tech Lead', accent: 'en-US', tone: 'friendly' },
  setting: 'meeting',
  opening_line: 'Morning!',
  opening_line_translation: '早上好！',
  focus_points: ['progress'],
  difficulty: 'core',
  max_turns: 10,
};

interface RpcCall {
  service: string;
  method: string;
  body?: unknown;
  options?: MicroRequestOptions;
  rawBody: Record<string, unknown>;
}

function fakeMicro(
  calls: RpcCall[],
  resolver: (method: string, body: Record<string, unknown>) => unknown
): MicroRequest {
  return (async <T>(
    service: string,
    method: string,
    body?: unknown,
    options?: MicroRequestOptions
  ) => {
    const rawBody = (body ?? {}) as Record<string, unknown>;
    calls.push({ service, method, body, options, rawBody });
    return resolver(method, rawBody) as T;
  }) as MicroRequest;
}

test('coach api maps snake_case UI models to camelCase RPC payloads', async () => {
  const calls: RpcCall[] = [];
  const micro = fakeMicro(calls, (method) => {
    if (method === 'CoachService.GetQuota') {
      return {
        limit: 100,
        used: 4,
        remaining: 96,
        resetsAt: '2026-09-28T00:00:00+08:00',
        enabled: true,
        llmConfigured: true,
      };
    }
    if (method === 'CoachService.Turn') {
      return {
        reply: 'Nice!',
        replyTranslation: '不错！',
        mood: 'friendly',
        turnIndex: 1,
        limitReached: false,
        feedback: {
          corrections: [
            { original: 'I goes', corrected: 'I go', explanationZh: '主谓一致' },
          ],
          betterPhrasing: null,
          expressions: [{ text: "Let's keep going.", translation: '我们继续吧。' }],
        },
        nextLines: [{ text: 'What about you?', translation: '你呢？' }],
      };
    }
    if (method === 'MaterialService.Profile') {
      return { kind: 'resume', profile: 'compact profile' };
    }
    return {};
  });
  const upload: ApiRequest = async () => {
    throw new Error('upload is not used');
  };
  const api = createCoachApi(micro, upload);

  const quota = await api.getQuota();
  assert.equal(quota.remaining, 96);
  assert.equal(quota.resets_at, '2026-09-28T00:00:00+08:00');
  assert.equal(quota.llm_configured, true);

  const controller = new AbortController();
  const turn = await api.turn(
    {
      scenario,
      scenario_id: 'standup_update',
      history: [{ role: 'user', content: 'Hello' }],
      user_text: 'Hello there',
      completed_turns: 2,
      mode: 'feedback',
      language: 'en-US',
      material: { kind: 'resume', profile: 'Rust' },
      scripted_reply: 'Morning!',
    },
    controller.signal
  );
  assert.equal(turn.reply_translation, '不错！');
  assert.equal(turn.turn_index, 1);
  assert.equal(turn.limit_reached, false);
  assert.equal(turn.feedback?.corrections[0]?.explanation_zh, '主谓一致');
  assert.equal(turn.next_lines?.[0]?.text, 'What about you?');

  assert.equal(calls[0]?.service, 'micro-rehearse-backend');
  assert.equal(calls[0]?.method, 'CoachService.GetQuota');
  assert.equal(calls[1]?.method, 'CoachService.Turn');
  assert.equal(calls[1]?.options?.signal, controller.signal);
  assert.equal(calls[1]?.rawBody.scenarioId, 'standup_update');
  assert.equal(calls[1]?.rawBody.userText, 'Hello there');
  assert.equal(calls[1]?.rawBody.completedTurns, 2);
  assert.equal(calls[1]?.rawBody.scriptedReply, 'Morning!');
  assert.deepEqual(calls[1]?.rawBody.material, { kind: 'resume', profile: 'Rust' });
  const wireScenario = calls[1]?.rawBody.scenario as Record<string, unknown>;
  assert.equal(wireScenario.openingLine, 'Morning!');
  assert.equal(wireScenario.maxTurns, 10);
  assert.equal((wireScenario.persona as Record<string, unknown>).accent, 'en-US');

  const profile = await api.profile({ kind: 'resume', text: 'raw resume' });
  assert.equal(profile.profile, 'compact profile');
  assert.equal(calls[2]?.method, 'MaterialService.Profile');
});

test('scenario listing and drafting use ScenarioService / CoachService RPCs', async () => {
  const calls: RpcCall[] = [];
  const micro = fakeMicro(calls, (method, body) => {
    if (method === 'ScenarioService.ListScenarios') {
      return {
        scenarios: [
          {
            id: 'standup_update',
            source: 'preset',
            category: 'daily',
            language: 'en-US',
            title: 'Daily Standup',
            description: 'Progress',
            persona: {
              name: 'Alex',
              role: 'Tech Lead',
              accent: 'en-US',
              tone: 'friendly',
            },
            setting: 'meeting',
            openingLine: 'Morning!',
            openingLineTranslation: '早上好！',
            focusPoints: ['progress'],
            difficulty: 'core',
            maxTurns: 10,
          },
        ],
      };
    }
    if (method === 'CoachService.DraftScenario') {
      return {
        scenario: {
          id: 'custom_1',
          source: 'custom',
          category: 'daily',
          language: body.language,
          title: '咖啡间闲聊',
          description: '和同事聊天',
          persona: { name: 'Alex', role: 'Colleague', tone: 'friendly' },
          setting: 'coffee_chat',
          openingLine: 'Hi!',
          focusPoints: ['small talk'],
          difficulty: 'easy',
          maxTurns: 6,
        },
      };
    }
    return {};
  });
  const api = createCoachApi(micro, async () => {
    throw new Error('upload is not used');
  });

  const scenarios = await api.listScenarios('en');
  assert.equal(calls[0]?.method, 'ScenarioService.ListScenarios');
  assert.deepEqual(calls[0]?.rawBody, { language: 'en-US' });
  assert.equal(scenarios[0]?.opening_line, 'Morning!');
  assert.equal(scenarios[0]?.opening_line_translation, '早上好！');
  assert.equal(scenarios[0]?.max_turns, 10);

  const draft = await api.draftScenario('cold call to a client', 'en');
  assert.equal(calls[1]?.method, 'CoachService.DraftScenario');
  assert.deepEqual(calls[1]?.rawBody, {
    description: 'cold call to a client',
    language: 'en-US',
  });
  assert.equal(draft.id, 'custom_1');
  assert.equal(draft.source, 'custom');
  assert.equal(draft.opening_line, 'Hi!');
  assert.equal(rehearsalListLanguage('en'), 'en-US');
  assert.equal(rehearsalListLanguage('zh-CN'), 'zh-CN');
});

test('summary, translate, podcast and settings RPC mappings', async () => {
  const calls: RpcCall[] = [];
  const micro = fakeMicro(calls, (method) => {
    if (method === 'CoachService.Summary') {
      return {
        overallZh: '整体不错',
        overallEn: 'Good overall',
        strengths: ['clear'],
        improvements: ['specific'],
        expressions: [{ text: 'Let us keep going.', translation: '我们继续吧。' }],
        stats: { turns: 2, userChars: 30, corrections: 1 },
        interviewFeedback: {
          starStructure: '完整',
          quantifiedImpact: '明确',
          weakSpots: ['结果量化'],
        },
      };
    }
    if (method === 'CoachService.Translate') {
      return { translation: '交期四十五天。' };
    }
    if (method === 'PodcastService.GetTranslations') {
      return {
        episodeId: 'ep-1',
        sourceHash: 'a'.repeat(64),
        translations: [
          {
            turnIndex: 0,
            speaker: 'A',
            sourceText: 'Hello',
            translation: '你好',
          },
        ],
        cached: true,
      };
    }
    if (method === 'PodcastService.GenerateTranslations') {
      return {
        episodeId: 'ep-1',
        sourceHash: 'a'.repeat(64),
        translations: [],
        cached: false,
      };
    }
    if (method === 'UserSettingsService.GetSettings') {
      return {
        settingsJson: JSON.stringify({
          theme: 'dark',
          language: 'en',
          speech: { provider: 'webspeech' },
          updated_at: '2026-11-02T00:00:00Z',
        }),
      };
    }
    if (method === 'UserSettingsService.UpdateSettings') {
      return {
        settingsJson: JSON.stringify({
          theme: 'dark',
          language: 'en',
          speech: { provider: 'webspeech' },
          updated_at: '2026-11-02T00:00:00Z',
        }),
      };
    }
    return {};
  });
  const api = createCoachApi(micro, async () => {
    throw new Error('upload is not used');
  });

  const summary = await api.summary({
    scenario,
    scenario_id: 'standup_update',
    history: [{ role: 'user', content: 'Hello' }],
    language: 'en-US',
  });
  assert.equal(calls[0]?.method, 'CoachService.Summary');
  assert.equal(summary.overall_zh, '整体不错');
  assert.equal(summary.stats.user_chars, 30);
  assert.equal(summary.interview_feedback?.star_structure, '完整');

  const translated = await api.translateInterpret('The lead time is forty five days.');
  assert.equal(calls[1]?.method, 'CoachService.Translate');
  assert.equal(translated.translation, '交期四十五天。');

  const translations = await api.getPodcastTranslations({
    episode_id: 'ep-1',
    source_hash: 'a'.repeat(64),
    title: 'Episode 1',
    turns: [{ speaker: 'A', text: 'Hello' }],
  });
  assert.equal(calls[2]?.method, 'PodcastService.GetTranslations');
  assert.equal(calls[2]?.rawBody.episodeId, 'ep-1');
  assert.equal(translations.translations[0]?.turn_index, 0);
  assert.equal(translations.translations[0]?.source_text, 'Hello');
  assert.equal(translations.cached, true);

  await api.generatePodcastTranslations({
    episode_id: 'ep-1',
    source_hash: 'a'.repeat(64),
    turns: [{ speaker: 'A', text: 'Hello' }],
  });
  assert.equal(calls[3]?.method, 'PodcastService.GenerateTranslations');

  const settings = await api.getSettings();
  assert.equal(calls[4]?.method, 'UserSettingsService.GetSettings');
  assert.equal(settings.theme, 'dark');
  assert.equal(settings.speech?.provider, 'webspeech');

  const saved = await api.putSettings({ theme: 'dark', language: 'en', speech: {} });
  assert.equal(calls[5]?.method, 'UserSettingsService.UpdateSettings');
  assert.equal(
    calls[5]?.rawBody.settingsJson,
    JSON.stringify({ theme: 'dark', language: 'en', speech: {} })
  );
  assert.equal(saved.updated_at, '2026-11-02T00:00:00Z');
});

test('multipart material upload stays on the HTTP compatibility endpoint', async () => {
  let seenPath = '';
  const upload: ApiRequest = async <T>(path: string) => {
    seenPath = path;
    return { text: 'resume', char_count: 6, likely_scanned: true, source: 'document' } as T;
  };
  const api = createCoachApi((async () => ({})) as MicroRequest, upload);
  const form = new FormData();
  form.append('docs', new Blob(['resume']), 'resume.pdf');
  const result = await api.extractInterviewText(form);
  assert.equal(seenPath, '/api/rehearse/material/text');
  assert.equal(result.char_count, 6);
});
