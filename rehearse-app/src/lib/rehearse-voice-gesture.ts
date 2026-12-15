import type { CoachSessionState } from './rehearse-session';

/** 按住说话向左拖动超过该距离（pt）进入「松开取消」热区。 */
export const HOLD_CANCEL_DX = -56;

/** 按住说话向上拖动超过该距离（pt）进入「松开锁定免提」热区。 */
export const HOLD_LOCK_DY = -48;

/** 按住说话继续上滑超过该距离（pt）立即锁定免提，无需再等松手。 */
export const HOLD_AUTO_LOCK_DY = -76;

/** 轻点麦克风的最大按下时长（ms）：轻点直接进入免提录音（兼顾单手长回答、Web 鼠标与无障碍点击）。 */
export const TAP_TO_LOCK_MAX_MS = 260;

/** 按住说话的最短有效时长（ms）：介于轻点与有效按住之间的蹭触视为误触取消。 */
export const MIN_HOLD_MS = 600;

export type HoldGestureZone = 'none' | 'cancel' | 'lock';

export type HoldReleaseAction = 'noop' | 'cancel' | 'lock' | 'too-short' | 'send';

export type IdleTrailingControl = 'stop' | 'replay';

/**
 * 根据手指相对按下起点的偏移判定当前所处手势热区。
 * 斜向拖动时取位移绝对值更大的主方向，避免同时点亮「取消」与「锁定」。
 */
export function resolveHoldGestureZone(dx: number, dy: number): HoldGestureZone {
  if (!Number.isFinite(dx) || !Number.isFinite(dy)) return 'none';
  const leftDist = dx < 0 ? -dx : 0;
  const upDist = dy < 0 ? -dy : 0;
  const lockReached = upDist >= Math.abs(HOLD_LOCK_DY);
  const cancelReached = leftDist >= Math.abs(HOLD_CANCEL_DX);
  if (lockReached && upDist >= leftDist) return 'lock';
  if (cancelReached && leftDist > upDist) return 'cancel';
  return 'none';
}

/** 上滑幅度足够大且处于锁定主方向时，直接切入免提锁定态。 */
export function shouldAutoLockHold(dx: number, dy: number, heldMs: number): boolean {
  if (heldMs < 120) return false;
  if (resolveHoldGestureZone(dx, dy) !== 'lock') return false;
  return dy <= HOLD_AUTO_LOCK_DY;
}

/**
 * 松开手指时的动作判定：
 * - 已在按住途中触发自动锁定时，松手保持录音（noop）；
 * - 落在取消热区 → 取消录音；
 * - 落在锁定热区，或属于 <=260ms 的明确轻点 → 进入免提锁定录音；
 * - 260ms~600ms 的短暂蹭触 → 提示按住时间过短并取消；
 * - >=600ms 的正常按住说话 → 松开立即发送。
 */
export function resolveHoldReleaseAction(input: {
  heldMs: number;
  zone: HoldGestureZone;
  alreadyLocked: boolean;
  tapToLockMaxMs?: number;
  minHoldMs?: number;
}): HoldReleaseAction {
  if (input.alreadyLocked) return 'noop';
  if (input.zone === 'cancel') return 'cancel';
  if (input.zone === 'lock') return 'lock';
  const tapMax = input.tapToLockMaxMs ?? TAP_TO_LOCK_MAX_MS;
  const minHold = input.minHoldMs ?? MIN_HOLD_MS;
  const held = Math.max(0, input.heldMs);
  if (held <= tapMax) return 'lock';
  if (held < minHold) return 'too-short';
  return 'send';
}

/**
 * 多句连续说话时的文本拼接：
 * 用户在长回答（如 STAR 面试）中途停顿换气时，系统 STT 会先结算前一句 final，
 * 再继续吐出下一句 interim/final。按语言边界补空格，保证多句无缝合为一轮回答。
 */
export function joinTranscriptSegments(prefix: string, nextSegment: string): string {
  const head = prefix.trim();
  const tail = nextSegment.trim();
  if (!head) return tail;
  if (!tail) return head;
  const headEndsCjk = /[\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]$/.test(head);
  const tailStartsCjk = /^[\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/.test(tail);
  if (headEndsCjk && tailStartsCjk) return `${head}${tail}`;
  if (/^[,.;:!?)]/.test(tail)) return `${head}${tail}`;
  return `${head} ${tail}`;
}

/** 将录音毫秒数格式化为等宽数字友好的 `m:ss`（如 `0:04`、`1:25`）。 */
export function formatRecordingDuration(elapsedMs: number): string {
  const totalSeconds = Math.max(0, Math.floor((Number.isFinite(elapsedMs) ? elapsedMs : 0) / 1000));
  const minutes = Math.floor(totalSeconds / 60);
  const seconds = totalSeconds % 60;
  return `${minutes}:${String(seconds).padStart(2, '0')}`;
}

/**
 * 空闲语音栏右侧按钮的上下文语义：
 * - 教练正在思考、朗读或云端转写中 → 显示「停止 / 打断」；
 * - 等待用户开口时 → 变为「重听上一句」，把高频重听放到拇指热区，不再放一个点了没反应的空停止键。
 */
export function resolveIdleTrailingControl(input: {
  sessionState: CoachSessionState;
  transcribing: boolean;
  startingMic: boolean;
  isSpeakingTts?: boolean;
}): IdleTrailingControl {
  if (
    input.transcribing ||
    input.startingMic ||
    input.isSpeakingTts ||
    input.sessionState === 'thinking' ||
    input.sessionState === 'speaking' ||
    input.sessionState === 'listening'
  ) {
    return 'stop';
  }
  return 'replay';
}
