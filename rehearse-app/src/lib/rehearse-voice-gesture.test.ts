import test from 'node:test';
import assert from 'node:assert/strict';
import {
  formatRecordingDuration,
  HOLD_AUTO_LOCK_DY,
  HOLD_CANCEL_DX,
  HOLD_LOCK_DY,
  joinTranscriptSegments,
  MIN_HOLD_MS,
  resolveHoldGestureZone,
  resolveHoldReleaseAction,
  resolveIdleTrailingControl,
  shouldAutoLockHold,
  TAP_TO_LOCK_MAX_MS,
} from './rehearse-voice-gesture';

test('resolves hold gesture zones and disambiguates diagonal drags', () => {
  assert.equal(resolveHoldGestureZone(0, 0), 'none');
  assert.equal(resolveHoldGestureZone(-20, -20), 'none');
  assert.equal(resolveHoldGestureZone(HOLD_CANCEL_DX, -10), 'cancel');
  assert.equal(resolveHoldGestureZone(-12, HOLD_LOCK_DY), 'lock');
  // 斜向拖动时按主方向归类，不会在两个提示态之间乱跳
  assert.equal(resolveHoldGestureZone(-80, -60), 'cancel');
  assert.equal(resolveHoldGestureZone(-60, -80), 'lock');
  assert.equal(resolveHoldGestureZone(Number.NaN, -80), 'none');
});

test('auto-locks hold only after deliberate upward drag past auto-lock threshold', () => {
  assert.equal(shouldAutoLockHold(0, HOLD_LOCK_DY, 300), false);
  assert.equal(shouldAutoLockHold(0, HOLD_AUTO_LOCK_DY, 80), false);
  assert.equal(shouldAutoLockHold(0, HOLD_AUTO_LOCK_DY, 240), true);
  assert.equal(shouldAutoLockHold(-100, HOLD_AUTO_LOCK_DY, 240), false);
});

test('maps tap, accidental brush, hold, cancel and lock on release', () => {
  // 途中已自动锁定时，松开手指保持免提录音
  assert.equal(
    resolveHoldReleaseAction({ heldMs: 900, zone: 'none', alreadyLocked: true }),
    'noop'
  );
  // 左滑到取消区时，无论按了多久都取消发送
  assert.equal(
    resolveHoldReleaseAction({ heldMs: 1800, zone: 'cancel', alreadyLocked: false }),
    'cancel'
  );
  // 上滑到锁定区松手 → 锁定免提
  assert.equal(
    resolveHoldReleaseAction({ heldMs: 420, zone: 'lock', alreadyLocked: false }),
    'lock'
  );
  // 轻点麦克风（<= 260ms）→ 切换为免提录音模式（支持单手长回答与桌面端点击）
  assert.equal(
    resolveHoldReleaseAction({ heldMs: TAP_TO_LOCK_MAX_MS, zone: 'none', alreadyLocked: false }),
    'lock'
  );
  // 260ms~600ms 之间的短暂蹭触 → 视为误触取消
  assert.equal(
    resolveHoldReleaseAction({ heldMs: 420, zone: 'none', alreadyLocked: false }),
    'too-short'
  );
  // >= 600ms 正常按住说话 → 松开直接发送
  assert.equal(
    resolveHoldReleaseAction({ heldMs: MIN_HOLD_MS, zone: 'none', alreadyLocked: false }),
    'send'
  );
});

test('joins multi-clause speech segments across mid-answer pauses', () => {
  assert.equal(joinTranscriptSegments('', 'First sentence.'), 'First sentence.');
  assert.equal(joinTranscriptSegments('First sentence.', ''), 'First sentence.');
  assert.equal(
    joinTranscriptSegments('We had two options.', 'We went with the slower path.'),
    'We had two options. We went with the slower path.'
  );
  assert.equal(joinTranscriptSegments('先说结论，', '再补排期细节。'), '先说结论，再补排期细节。');
});

test('formats recording duration with tabular minute and two-digit seconds', () => {
  assert.equal(formatRecordingDuration(-100), '0:00');
  assert.equal(formatRecordingDuration(0), '0:00');
  assert.equal(formatRecordingDuration(4_200), '0:04');
  assert.equal(formatRecordingDuration(65_900), '1:05');
});

test('switches trailing idle control between active stop and coach replay', () => {
  assert.equal(
    resolveIdleTrailingControl({
      sessionState: 'idle',
      transcribing: false,
      startingMic: false,
    }),
    'replay'
  );
  assert.equal(
    resolveIdleTrailingControl({
      sessionState: 'thinking',
      transcribing: false,
      startingMic: false,
    }),
    'stop'
  );
  assert.equal(
    resolveIdleTrailingControl({
      sessionState: 'speaking',
      transcribing: false,
      startingMic: false,
    }),
    'stop'
  );
  assert.equal(
    resolveIdleTrailingControl({
      sessionState: 'idle',
      transcribing: true,
      startingMic: false,
    }),
    'stop'
  );
});
