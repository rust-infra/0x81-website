import test from 'node:test';
import assert from 'node:assert/strict';
import { apiRequestWithDeps, microRequestWithDeps } from './api-client';
import { ApiError } from './api-error';

test('apiRequestWithDeps returns the data envelope and sends bearer auth', async () => {
  let seenAuth = '';
  const value = await apiRequestWithDeps<{ remaining: number }>('/quota', {}, {
    baseUrl: 'http://example.test',
    getToken: async () => 'jwt',
    fetchImpl: (async (_input: RequestInfo | URL, init?: RequestInit) => {
      seenAuth = String((init?.headers as Record<string, string>).Authorization);
      return new Response(
        JSON.stringify({ success: true, data: { remaining: 96 } }),
        { status: 200 }
      );
    }) as typeof fetch,
  });

  assert.equal(seenAuth, 'Bearer jwt');
  assert.equal(value.remaining, 96);
});

test('apiRequestWithDeps preserves structured 429 details', async () => {
  try {
    await apiRequestWithDeps('/turn', {}, {
      baseUrl: 'http://example.test',
      getToken: async () => 'jwt',
      fetchImpl: (async () =>
        new Response(
          JSON.stringify({
            success: false,
            error: {
              code: 429,
              reason: 'coach_quota_exceeded',
              message: 'limited',
              limit: 2,
              used: 2,
            },
          }),
          { status: 429 }
        )) as typeof fetch,
    });
    assert.fail('expected ApiError');
  } catch (error) {
    assert.ok(error instanceof ApiError);
    assert.equal(error.status, 429);
    assert.equal(error.reason, 'coach_quota_exceeded');
    assert.equal((error.details as { limit?: number }).limit, 2);
  }
});

test('apiRequestWithDeps notifies on 401 so the app can drop a stale token', async () => {
  let notified = 0;
  try {
    await apiRequestWithDeps('/quota', {}, {
      baseUrl: 'http://example.test',
      getToken: async () => 'expired-jwt',
      onUnauthorized: () => {
        notified += 1;
      },
      fetchImpl: (async () =>
        new Response(
          JSON.stringify({ success: false, error: { code: 401, message: 'Account is not active' } }),
          { status: 401 }
        )) as typeof fetch,
    });
    assert.fail('expected ApiError');
  } catch (error) {
    assert.ok(error instanceof ApiError);
    assert.equal(error.status, 401);
  }
  assert.equal(notified, 1);
});

test('apiRequestWithDeps leaves other failures alone', async () => {
  let notified = 0;
  try {
    await apiRequestWithDeps('/quota', {}, {
      baseUrl: 'http://example.test',
      getToken: async () => 'jwt',
      onUnauthorized: () => {
        notified += 1;
      },
      fetchImpl: (async () =>
        new Response(JSON.stringify({ success: false, error: { code: 500, message: 'boom' } }), {
          status: 500,
        })) as typeof fetch,
    });
    assert.fail('expected ApiError');
  } catch (error) {
    assert.ok(error instanceof ApiError);
    assert.equal(error.status, 500);
  }
  assert.equal(notified, 0);
});

test('microRequestWithDeps posts micro protocol headers and returns the RPC payload', async () => {
  let seenUrl = '';
  let seenInit: RequestInit | undefined;
  const payload = await microRequestWithDeps<{ translation: string }>(
    'micro-rehearse-backend',
    'CoachService.Translate',
    { text: 'Hello' },
    {
      baseUrl: 'http://gateway.test',
      getToken: async () => 'jwt',
      getLanguage: () => 'zh-CN',
      fetchImpl: (async (input: RequestInfo | URL, init?: RequestInit) => {
        seenUrl = String(input);
        seenInit = init;
        return new Response(JSON.stringify({ translation: '你好' }), {
          status: 200,
        });
      }) as typeof fetch,
    }
  );

  assert.equal(seenUrl, 'http://gateway.test/api/v1');
  assert.equal(seenInit?.method, 'POST');
  const headers = seenInit?.headers as Record<string, string>;
  assert.equal(headers.Authorization, 'Bearer jwt');
  assert.equal(headers['Micro-Service'], 'micro-rehearse-backend');
  assert.equal(headers['Micro-Method'], 'CoachService.Translate');
  assert.equal(headers['Content-Type'], 'application/json');
  assert.equal(headers['Accept-Language'], 'zh-CN');
  assert.deepEqual(JSON.parse(String(seenInit?.body)), { text: 'Hello' });
  assert.equal(payload.translation, '你好');
});

test('microRequestWithDeps turns non-zero result.errCode into ApiError', async () => {
  try {
    await microRequestWithDeps(
      'micro-rehearse-backend',
      'CoachService.Turn',
      {},
      {
        baseUrl: 'http://gateway.test',
        getToken: async () => 'jwt',
        fetchImpl: (async () =>
          new Response(
            JSON.stringify({
              result: {
                errCode: 42900,
                message: '今日职演配额已用完',
                fields: {
                  reason: 'coach_quota_exceeded',
                  limit: 2,
                  used: 2,
                },
              },
            }),
            { status: 200 }
          )) as typeof fetch,
      }
    );
    assert.fail('expected ApiError');
  } catch (error) {
    assert.ok(error instanceof ApiError);
    assert.equal(error.status, 429);
    assert.equal(error.errCode, 42900);
    assert.equal(error.reason, 'coach_quota_exceeded');
    assert.equal(error.message, '今日职演配额已用完');
    assert.equal((error.details as { limit?: number }).limit, 2);
  }
});

test('microRequestWithDeps handles gateway 401 and logs the user out', async () => {
  let notified = 0;
  try {
    await microRequestWithDeps(
      'micro-rehearse-backend',
      'CoachService.GetQuota',
      {},
      {
        baseUrl: 'http://gateway.test',
        getToken: async () => 'expired-jwt',
        onUnauthorized: () => {
          notified += 1;
        },
        fetchImpl: (async () =>
          new Response(
            JSON.stringify({
              id: 'micro-gateway',
              code: 401,
              detail: '用户令牌无效',
              status: 'Unauthorized',
            }),
            { status: 401 }
          )) as typeof fetch,
      }
    );
    assert.fail('expected ApiError');
  } catch (error) {
    assert.ok(error instanceof ApiError);
    assert.equal(error.status, 401);
    assert.equal(error.message, '用户令牌无效');
  }
  assert.equal(notified, 1);
});
