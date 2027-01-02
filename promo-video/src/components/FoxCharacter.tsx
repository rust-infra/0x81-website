import React from 'react';

/**
 * InkSpeak 小狐狸可动绑定角色（纯 SVG 分层部件）。
 * 所有动作都由时间 t（秒）驱动：挥手 / 眨眼 / 口型同步 / 耳朵抖动 / 尾巴摇摆 /
 * 点头 / 蹦跳 / 话筒余摆，不是对一张静态图做位移。
 */

export const FOX_TALK_LINES = [
  {start: 0.85, end: 2.85},
  {start: 3.08, end: 5.0},
] as const;

/** 右手挥手的时间段（第一句 + 片尾） */
export const FOX_WAVE_RANGES = [
  {start: 0.95, end: 2.8},
  {start: 5.95, end: 7.45},
] as const;

export const FOX_LOCKUP_START = 5.15;
export const FOX_INTRO_SECONDS = 8.0;

const ORANGE = '#E8803C';
const CREAM = '#FFF3DF';
const COAT = '#FFFDF8';
const COAT_SHADE = '#F1DFC4';
const NAVY = '#1F2A44';
const BLUE = '#3E6BA8';
const BLUE_LIGHT = '#7FA8D9';
const BLUSH = '#F6A58D';
const BLINK_TIMES = [0.95, 2.35, 3.95, 4.65, 6.15, 7.35];
const EAR_TWITCH_TIMES = [1.2, 3.45, 5.35, 6.9];

const clamp01 = (v: number) => Math.min(1, Math.max(0, v));
const smooth = (x: number) => {
  const c = clamp01(x);
  return c * c * (3 - 2 * c);
};
/** 0→1→0 的平滑包络 */
const pulse = (t: number, start: number, end: number, inDur = 0.25, outDur = 0.25) => {
  if (t <= start || t >= end) return 0;
  return smooth(Math.min((t - start) / inDur, (end - t) / outDur));
};

const speakingOf = (t: number) => {
  let v = 0;
  for (const l of FOX_TALK_LINES) v = Math.max(v, pulse(t, l.start, l.end, 0.12, 0.12));
  return v;
};

export const FoxCharacter: React.FC<{t: number}> = ({t}) => {
  const speaking = speakingOf(t);

  // ── 口型：说话时按不规则节奏开合 ─────────────────────────────
  let mouth = 0;
  for (const l of FOX_TALK_LINES) {
    const e = pulse(t, l.start, l.end, 0.12, 0.12);
    if (e > 0) {
      const flap = 0.5 + 0.5 * Math.sin(t * 14 + Math.sin(t * 6.3) * 1.8);
      const pause = 0.35 + 0.65 * (0.5 + 0.5 * Math.sin(t * 5.1 + 0.7));
      mouth = Math.max(mouth, e * (0.15 + 0.85 * flap * pause));
    }
  }

  // ── 眨眼 ───────────────────────────────────────────────────────
  let blink = 0;
  for (const b of BLINK_TIMES) {
    const local = t - b;
    if (local > 0 && local < 0.16) blink = Math.max(blink, Math.sin((local / 0.16) * Math.PI));
  }
  const eyeScaleY = 1 - 0.92 * blink;

  // ── 耳朵抖动 ───────────────────────────────────────────────────
  let earTwitch = 0;
  for (let i = 0; i < EAR_TWITCH_TIMES.length; i++) {
    const local = t - EAR_TWITCH_TIMES[i];
    if (local > 0 && local < 0.32) {
      const sign = i % 2 === 0 ? 1 : -1;
      earTwitch += sign * Math.sin((local / 0.32) * Math.PI * 2) * 7 * (1 - local / 0.32);
    }
  }
  const earIdle = Math.sin(t * 1.7) * 1.5;

  // ── 身体弹跳 / 挤压回弹 ────────────────────────────────────────
  const enterP = clamp01((t - 0.05) / 0.55);
  const enterLift = t > 0.05 && t < 0.6 ? Math.sin(enterP * Math.PI) * 36 : 0;
  const landAge = t - 0.58;
  const landSquash = landAge > 0 && landAge < 0.6 ? Math.exp(-landAge * 11) * Math.cos(landAge * 26) * 0.07 : 0;

  const jumpAge = t - 5.02;
  const jumpP = jumpAge > 0 && jumpAge < 0.58 ? jumpAge / 0.58 : 0;
  const jumpLift = jumpP > 0 ? Math.sin(jumpP * Math.PI) * 28 : 0;
  const jumpEnv = pulse(t, 5.0, 5.64, 0.12, 0.18);

  const bob = Math.sin(t * 2.3) * 3.5 + speaking * Math.abs(Math.sin(t * 6.2)) * 2.2;
  const lift = enterLift + jumpLift;
  const squash = landSquash - jumpEnv * 0.025;
  const scaleX = 1 + squash * 0.55;
  const scaleY = 1 - squash;

  // ── 头部 / 表情 ────────────────────────────────────────────────
  const waveEnv = Math.max(...FOX_WAVE_RANGES.map((r) => pulse(t, r.start, r.end, 0.28, 0.3)));
  const gesture = pulse(t, 3.02, 5.02, 0.3, 0.3);
  const headTilt =
    Math.sin(t * 1.15) * 1.8 - 2.5 + Math.sin(t * 3.1) * 2 * waveEnv + 2 * gesture;
  const headNod = gesture * Math.sin(t * 9) * 2 + speaking * Math.sin(t * 12) * 1.2;
  const headY = headNod - waveEnv * 2;
  const browY = -4.5 * speaking - 3.5 * waveEnv - 4 * jumpEnv + Math.sin(t * 1.4) * 0.8;
  const pupilX = Math.sin(t * 0.85) * 3 + waveEnv * 3.5;
  const pupilY = Math.sin(t * 0.62) * 1.6 - jumpEnv * 2;

  // ── 手臂：右手挥动，左手第二句摊开示意 ─────────────────────────
  const waveOsc = Math.sin(t * 9.5) * 7.5 * waveEnv;
  const rightArmAngle = -120 * waveEnv + waveOsc - 24 * jumpEnv + Math.sin(t * 1.6) * 1.6;
  const rightPawAngle = Math.sin(t * 9.5 + 0.6) * 8 * waveEnv;
  const leftArmAngle =
    14 * gesture + Math.sin(t * 8) * 4 * gesture + 10 * jumpEnv + Math.sin(t * 1.7) * 1.4;
  const leftPawAngle = Math.sin(t * 8 + 0.8) * 6 * gesture;

  // ── 尾巴 / 领带 / 话筒 ─────────────────────────────────────────
  const tailAngle =
    Math.sin(t * (5.2 + 3.5 * speaking)) * (10 + 5 * speaking) + jumpEnv * 12 + waveEnv * 4;
  const tieAngle = Math.sin(t * 3.1) * 3.2 + jumpEnv * 10 + speaking * Math.sin(t * 7) * 2;
  const micSwing = Math.sin(t * 2.2) * 2.5 + speaking * Math.sin(t * 13) * 1.6 + waveEnv * 2;

  const eyeTransform = (cx: number) => `translate(${cx} 178) scale(1 ${eyeScaleY}) translate(${-cx} -178)`;

  return (
    <g
      transform={`translate(0 ${bob - lift}) translate(260 686) scale(${scaleX * 0.94} ${scaleY * 0.94}) translate(-260 -686)`}
    >
      {/* 尾巴（最底层，摇摆） */}
      <g transform={`rotate(${tailAngle} 420 646)`}>
        <path
          d="M 410 658 C 462 654 520 600 508 520 C 503 486 468 474 448 504 C 435 528 437 580 398 622 Z"
          fill={ORANGE}
          stroke={NAVY}
          strokeWidth={8}
          strokeLinejoin="round"
        />
        <path
          d="M 508 524 C 503 486 468 474 448 504 C 474 492 498 503 508 524 Z"
          fill={CREAM}
          stroke={NAVY}
          strokeWidth={7}
          strokeLinejoin="round"
        />
      </g>

      {/* 脖子 */}
      <rect x={226} y={336} width={68} height={86} rx={24} fill={ORANGE} stroke={NAVY} strokeWidth={8} />

      {/* 外套躯干 */}
      <path
        d="M 168 400 C 128 418 100 490 92 690 L 428 690 C 420 490 392 418 352 400 C 320 386 200 386 168 400 Z"
        fill={COAT}
        stroke={NAVY}
        strokeWidth={9}
        strokeLinejoin="round"
      />
      {/* 翻领 */}
      <path
        d="M 180 410 C 150 438 138 520 132 690 L 208 690 C 204 560 214 470 236 436 Z"
        fill={CREAM}
        stroke={NAVY}
        strokeWidth={7}
        strokeLinejoin="round"
      />
      <path
        d="M 340 410 C 370 438 382 520 388 690 L 312 690 C 316 560 306 470 284 436 Z"
        fill={CREAM}
        stroke={NAVY}
        strokeWidth={7}
        strokeLinejoin="round"
      />

      {/* 蓝色领结 + 领带 */}
      <path
        d="M 156 406 C 190 440 330 440 364 406 L 374 462 C 335 494 185 494 146 462 Z"
        fill={BLUE}
        stroke={NAVY}
        strokeWidth={8}
        strokeLinejoin="round"
      />
      <g transform={`rotate(${tieAngle} 262 470)`}>
        <path
          d="M 246 470 L 278 470 L 292 570 L 270 610 L 246 570 Z"
          fill={BLUE}
          stroke={NAVY}
          strokeWidth={8}
          strokeLinejoin="round"
        />
        <path d="M 262 486 L 272 486 L 276 560 L 262 576 Z" fill={BLUE_LIGHT} opacity={0.55} />
      </g>

      {/* 头部（整体绕脖子倾斜 / 点头） */}
      <g transform={`rotate(${headTilt} 260 392) translate(0 ${headY})`}>
        {/* 耳朵 */}
        <g transform={`rotate(${earTwitch + earIdle} 158 128)`}>
          <path d="M 122 160 L 100 46 L 206 104 Z" fill={ORANGE} stroke={NAVY} strokeWidth={9} strokeLinejoin="round" />
          <path d="M 134 134 L 120 72 L 180 106 Z" fill={CREAM} stroke={NAVY} strokeWidth={6} strokeLinejoin="round" />
          <path d="M 100 46 L 122 72 L 110 96 Z" fill={NAVY} />
        </g>
        <g transform={`rotate(${earTwitch * -1 - earIdle} 362 128)`}>
          <path d="M 398 160 L 420 46 L 314 104 Z" fill={ORANGE} stroke={NAVY} strokeWidth={9} strokeLinejoin="round" />
          <path d="M 386 134 L 400 72 L 340 106 Z" fill={CREAM} stroke={NAVY} strokeWidth={6} strokeLinejoin="round" />
          <path d="M 420 46 L 398 72 L 410 96 Z" fill={NAVY} />
        </g>

        {/* 头 */}
        <path
          d="M 92 212 C 92 138 158 98 260 98 C 362 98 428 138 428 212 C 428 296 362 366 260 366 C 158 366 92 296 92 212 Z"
          fill={ORANGE}
          stroke={NAVY}
          strokeWidth={10}
          strokeLinejoin="round"
        />

        {/* 头戴耳机：头梁 */}
        <path d="M 140 214 C 146 96 374 96 380 214" fill="none" stroke={NAVY} strokeWidth={36} strokeLinecap="round" />
        <path d="M 140 214 C 146 96 374 96 380 214" fill="none" stroke={BLUE} strokeWidth={23} strokeLinecap="round" />

        {/* 腮红 */}
        <ellipse cx={154} cy={262} rx={22} ry={12} fill={BLUSH} opacity={0.65} />
        <ellipse cx={366} cy={262} rx={22} ry={12} fill={BLUSH} opacity={0.65} />

        {/* 奶油色口鼻区 */}
        <path
          d="M 170 252 C 170 212 208 202 260 202 C 312 202 350 212 350 252 C 350 314 314 352 260 352 C 206 352 170 314 170 252 Z"
          fill={CREAM}
          stroke={NAVY}
          strokeWidth={8}
          strokeLinejoin="round"
        />

        {/* 眼睛（可眨眼、眼珠转动） */}
        {[198, 322].map((cx) => (
          <g key={cx} transform={eyeTransform(cx)}>
            <ellipse cx={cx} cy={178} rx={27} ry={30} fill="#FFFFFF" stroke={NAVY} strokeWidth={7} />
            <circle cx={cx + pupilX} cy={186 + pupilY} r={13} fill={NAVY} />
            <circle cx={cx + pupilX - 4.5} cy={181 + pupilY} r={4.5} fill="#FFFFFF" />
            <circle cx={cx + pupilX + 5.5} cy={191 + pupilY} r={2} fill="#FFFFFF" opacity={0.75} />
          </g>
        ))}

        {/* 眉毛（随语气上扬） */}
        <path
          d={`M 180 ${138 + browY} Q 198 ${128 + browY} 218 ${134 + browY}`}
          fill="none"
          stroke={NAVY}
          strokeWidth={6}
          strokeLinecap="round"
        />
        <path
          d={`M 302 ${134 + browY} Q 322 ${128 + browY} 340 ${138 + browY}`}
          fill="none"
          stroke={NAVY}
          strokeWidth={6}
          strokeLinecap="round"
        />

        {/* 鼻子 */}
        <ellipse cx={260} cy={242} rx={21} ry={14} fill={NAVY} />
        <ellipse cx={255} cy={238} rx={5} ry={3} fill="#FFFFFF" opacity={0.4} />

        {/* 嘴：闭嘴微笑 ↔ 张口说话 */}
        <path
          d="M 222 288 Q 260 314 298 288"
          fill="none"
          stroke={NAVY}
          strokeWidth={8}
          strokeLinecap="round"
          opacity={clamp01(1 - mouth * 3)}
        />
        <g
          transform={`translate(260 290) scale(${0.62 + 0.38 * mouth} ${Math.max(0.02, mouth)}) translate(-260 -290)`}
          opacity={mouth > 0.03 ? 1 : 0}
        >
          <path
            d="M 226 288 Q 260 302 294 288 Q 290 330 260 334 Q 230 330 226 288 Z"
            fill="#33222E"
            stroke={NAVY}
            strokeWidth={7}
            strokeLinejoin="round"
          />
          <path
            d="M 240 318 Q 260 304 280 318 Q 272 332 260 332 Q 248 332 240 318 Z"
            fill="#E4572E"
          />
        </g>

        {/* 耳机耳罩 */}
        <rect x={104} y={192} width={66} height={148} rx={32} fill={NAVY} />
        <rect x={111} y={199} width={52} height={134} rx={26} fill={BLUE} />
        <rect x={122} y={214} width={15} height={70} rx={7.5} fill={BLUE_LIGHT} opacity={0.55} />
        <rect x={350} y={192} width={66} height={148} rx={32} fill={NAVY} />
        <rect x={357} y={199} width={52} height={134} rx={26} fill={BLUE} />
        <rect x={368} y={214} width={15} height={70} rx={7.5} fill={BLUE_LIGHT} opacity={0.55} />

        {/* 麦克风话筒杆（随说话 / 动作轻摆） */}
        <g transform={`rotate(${micSwing} 400 330)`}>
          <path d="M 400 330 C 440 328 462 338 465 364" fill="none" stroke={NAVY} strokeWidth={9} strokeLinecap="round" />
          <ellipse cx={466} cy={380} rx={17} ry={22} fill={BLUE} stroke={NAVY} strokeWidth={7} />
          <ellipse cx={461} cy={374} rx={5} ry={7} fill={BLUE_LIGHT} opacity={0.6} />
        </g>
      </g>

      {/* 左臂（第二句摊开示意）：画在头部之后，保证手势在前景 */}
      <g transform={`rotate(${leftArmAngle} 172 448)`}>
        <path
          d="M 152 430 C 118 466 92 560 90 630 C 90 652 118 662 136 648 C 158 614 176 520 190 458 Z"
          fill={COAT}
          stroke={NAVY}
          strokeWidth={9}
          strokeLinejoin="round"
        />
        <path
          d="M 150 454 C 130 502 116 572 114 628"
          stroke={COAT_SHADE}
          strokeWidth={10}
          fill="none"
          strokeLinecap="round"
        />
        <g transform={`rotate(${leftPawAngle} 112 652)`}>
          <ellipse cx={112} cy={652} rx={40} ry={27} fill={ORANGE} stroke={NAVY} strokeWidth={8} />
          <path d="M 98 648 v 12 M 113 644 v 15 M 128 648 v 12" stroke={NAVY} strokeWidth={5} strokeLinecap="round" opacity={0.5} />
        </g>
      </g>

      {/* 右臂（挥手）：绕肩膀旋转抬起，落在头部右侧 */}
      <g transform={`translate(340 444) rotate(${rightArmAngle}) scale(0.96) translate(-340 -444)`}>
        <path
          d="M 356 428 C 392 462 420 556 422 632 C 422 654 392 664 374 650 C 350 616 332 520 316 456 Z"
          fill={COAT}
          stroke={NAVY}
          strokeWidth={9}
          strokeLinejoin="round"
        />
        <path
          d="M 358 452 C 378 500 394 572 398 628"
          stroke={COAT_SHADE}
          strokeWidth={10}
          fill="none"
          strokeLinecap="round"
        />
        <g transform={`rotate(${rightPawAngle} 400 654)`}>
          <ellipse cx={400} cy={654} rx={38} ry={26} fill={ORANGE} stroke={NAVY} strokeWidth={8} />
          <path d="M 386 650 v 12 M 401 646 v 15 M 416 650 v 12" stroke={NAVY} strokeWidth={5} strokeLinecap="round" opacity={0.5} />
        </g>
      </g>
    </g>
  );
};
