import React from 'react';
import {interpolate, spring, useCurrentFrame, useVideoConfig} from 'remotion';
import {C, clamp, easeInOutCubic, fontStack, HEIGHT, WIDTH} from '../theme';
import type {MascotLine} from '../types';

const FUR = '#EE8A4F';
const FUR_DARK = '#D66F38';
const CREAM = '#FFF4E2';
const DARK = '#3A261A';
const BLUSH = '#F6A58D';
const EAR_INNER = '#7A4A33';

const FOX_W = 190;
const FOX_H = 208;
/** 没有指定位置时的停靠点：画面右下角 */
const DEFAULT_POS = {x: 980, y: 1332};
/** 换位跳跃的弧线时长（秒） */
const HOP_SECONDS = 0.62;

type Pos = {x: number; y: number};

const posOf = (line: MascotLine): Pos => ({
  x: line.x ?? DEFAULT_POS.x,
  y: line.y ?? DEFAULT_POS.y,
});

/**
 * 小狐狸讲解员：每句台词换一个停靠点（左/右两侧、上下错落），
 * 换位时蹦跳过去、落地回弹；说话时嘴巴开合、尾巴摇摆、定时眨眼，
 * 落地时带挥手 / 蹦高 / 转圈等小动作。
 */
export const Mascot: React.FC<{lines: MascotLine[]}> = ({lines}) => {
  const frame = useCurrentFrame();
  const {fps} = useVideoConfig();
  const t = frame / fps;

  // 当前台词；没有台词时停在最近一条已开始过的台词的位置
  let activeIndex = -1;
  for (let i = 0; i < lines.length; i++) {
    const l = lines[i];
    if (t >= l.start && t < l.end) activeIndex = i;
  }
  const active = activeIndex >= 0 ? lines[activeIndex] : undefined;
  const lastStartedIndex = lines.reduce(
    (acc, l, i) => (t >= l.start ? i : acc),
    -1,
  );
  const currentIndex = activeIndex >= 0 ? activeIndex : lastStartedIndex;
  const from: Pos =
    currentIndex > 0 ? posOf(lines[currentIndex - 1]) : DEFAULT_POS;
  const target: Pos =
    currentIndex >= 0 ? posOf(lines[currentIndex]) : DEFAULT_POS;

  // 换位进度：最近一条台词开始后的 0→1（用于水平/垂直位移），再叠一条抛物线跳弧
  const moveStart = currentIndex >= 0 ? lines[currentIndex].start : 0;
  const moveAge = Math.max(0, t - moveStart);
  const moveP = clamp(moveAge / HOP_SECONDS, 0, 1);
  const eased = easeInOutCubic(moveP);
  const arc = Math.sin(Math.PI * moveP) * 86;
  const moving = moveP < 1;

  // 落地回弹（位移结束后的 squash & stretch）：spring 从 0→1，落地瞬间压扁再弹回
  const settleAge = moveAge - HOP_SECONDS;
  const settle = settleAge > 0 ? spring({frame: Math.round(settleAge * fps), fps, config: {damping: 8, stiffness: 220, mass: 0.6}}) : 0;
  const landed = settleAge >= 0;
  // 落地第一帧 settle=0 → 压扁最狠；弹回后回到 1 → 恢复原状
  const squash = landed ? 1 - settle : 0;
  const scaleX = 1 + squash * 0.1 - (moving ? 0.05 : 0);
  const scaleY = 1 - squash * 0.1 + (moving ? 0.07 : 0);

  const x = from.x + (target.x - from.x) * eased;
  const y = from.y + (target.y - from.y) * eased - arc;
  const travelDir = Math.sign(target.x - from.x);

  // 常驻生动感
  const bob = Math.abs(Math.sin(t * 3.2)) * 7;
  const sway = Math.sin(t * 2.1) * 3.2;
  const tailSway = Math.sin(t * (moving ? 9 : 4.2)) * (moving ? 18 : 13);
  const cycle = t % 2.6;
  const blink = cycle > 2.42 && cycle < 2.54 ? 0.1 : 1;
  const talking = active ? 0.5 + 0.5 * Math.sin(t * 24) : 0;
  const earTwitch = Math.sin(t * 1.7) > 0.93 ? Math.sin(t * 30) * 5 : 0;
  // 偶尔原地小蹦一下
  const idleHop = !moving && !active ? Math.max(0, Math.sin(t * 5.2)) * 8 : 0;

  // 落地动作
  const actionAge = moveAge - HOP_SECONDS;
  const actionP = clamp(actionAge / 0.9, 0, 1);
  let actionRotate = 0;
  let actionLift = 0;
  let actionFlip = active?.flip ? -1 : 1;
  switch (active?.action ?? 'idle') {
    case 'wave':
      // 左右摆动挥手
      actionRotate = Math.sin(actionP * Math.PI * 5) * (1 - actionP) * 9;
      break;
    case 'jump': {
      // 再蹦一次
      const hop = Math.sin(actionP * Math.PI);
      actionLift = hop * 58;
      break;
    }
    case 'point': {
      // 朝手机方向探身
      const toward = Math.sin(actionP * Math.PI);
      actionRotate = travelDir * 0 + 8 * toward;
      break;
    }
    case 'spin': {
      // 原地转半圈再转回来（不出现负缩放的压扁瞬间）
      const p = easeInOutCubic(actionP);
      actionFlip = (active?.flip ? -1 : 1) * Math.cos(p * Math.PI * 2);
      break;
    }
    default:
      break;
  }

  const foxRotate =
    sway +
    travelDir * (moving ? 9 * Math.sin(moveP * Math.PI) : 0) +
    actionRotate;
  const translateY = bob + idleHop - actionLift;

  // 气泡朝向：狐狸在左半区 → 气泡在狐狸右上；在右半区 → 左上
  const onLeft = x < WIDTH / 2;
  const side = onLeft ? 1 : -1;
  const bubbleW = 260;
  const bubbleLeft = clamp(
    onLeft ? x + 52 : x - 52 - bubbleW,
    16,
    WIDTH - 16 - bubbleW,
  );
  // 气泡底部贴在狐狸头顶上方，跟随跳弧一起动
  const bubbleBottom = HEIGHT - (y - FOX_H * 0.78) + 4;

  const bubbleIn = active
    ? spring({
        frame: frame - Math.round(active.start * fps),
        fps,
        config: {damping: 12, stiffness: 210, mass: 0.65},
      })
    : 0;
  const bubbleOut = active
    ? interpolate(
        frame,
        [Math.round((active.end - 0.22) * fps), Math.round(active.end * fps)],
        [1, 0],
        {extrapolateLeft: 'clamp', extrapolateRight: 'clamp'},
      )
    : 1;

  return (
    <>
      {/* 讲解气泡：跟随狐狸位置 */}
      {active ? (
        <div
          style={{
            position: 'absolute',
            left: bubbleLeft,
            bottom: bubbleBottom,
            width: bubbleW,
            padding: '13px 18px',
            borderRadius: 24,
            borderBottomLeftRadius: onLeft ? 24 : 8,
            borderBottomRightRadius: onLeft ? 8 : 24,
            background: 'rgba(255,252,245,0.97)',
            border: `2px solid ${C.accentSoft}`,
            boxShadow: '0 16px 32px rgba(120,84,40,0.2)',
            fontFamily: fontStack,
            fontSize: 23,
            fontWeight: 800,
            lineHeight: 1.25,
            color: C.ink,
            textAlign: 'center',
            boxSizing: 'border-box',
            opacity: Math.min(1, bubbleIn * 1.4) * bubbleOut,
            transform: `scale(${0.72 + 0.28 * bubbleIn}) rotate(${side * -2}deg)`,
            transformOrigin: onLeft ? '0% 100%' : '100% 100%',
          }}
        >
          {active.text}
          {/* 气泡小尾巴指向狐狸 */}
          <div
            style={{
              position: 'absolute',
              left: onLeft ? 22 : undefined,
              right: onLeft ? undefined : 22,
              bottom: -11,
              width: 20,
              height: 20,
              background: 'rgba(255,252,245,0.97)',
              borderRight: `2px solid ${C.accentSoft}`,
              borderBottom: `2px solid ${C.accentSoft}`,
              transform: 'rotate(45deg)',
              borderRadius: 4,
            }}
          />
        </div>
      ) : null}

      {/* 小狐狸本体：绕脚底换位 */}
      <div
        style={{
          position: 'absolute',
          left: x - FOX_W / 2,
          top: y - FOX_H,
          width: FOX_W,
          height: FOX_H,
          transformOrigin: '50% 100%',
          // 用独立 translate/rotate/scale 属性，避免 CSS scale(-1,1) 与 SVG 滤镜组合在部分渲染器下失效
          translate: `0px ${translateY}px`,
          rotate: `${foxRotate}deg`,
          scale: `${actionFlip * scaleX} ${scaleY}`,
          filter: 'drop-shadow(0 18px 22px rgba(120,84,40,0.26))',
        }}
      >
        <svg width={FOX_W} height={FOX_H} viewBox="0 0 220 240" fill="none">
          {/* 尾巴 */}
          <g transform={`rotate(${tailSway} 168 196)`}>
            <path
              d="M160 206 C 210 200 232 160 214 122 C 202 96 172 104 168 136 C 164 164 150 180 140 190 Z"
              fill={FUR_DARK}
            />
            <path
              d="M214 122 C 202 96 172 104 168 136 C 182 128 198 126 214 122 Z"
              fill={CREAM}
            />
          </g>

          {/* 身体 */}
          <path
            d="M62 214 C 52 166 72 132 110 132 C 148 132 168 166 158 214 C 150 228 70 228 62 214 Z"
            fill={FUR}
          />
          <ellipse cx="110" cy="188" rx="32" ry="34" fill={CREAM} />
          {/* 前爪 */}
          <ellipse cx="86" cy="222" rx="17" ry="10" fill={FUR_DARK} />
          <ellipse cx="134" cy="222" rx="17" ry="10" fill={FUR_DARK} />
          <ellipse cx="86" cy="224" rx="11" ry="6" fill={CREAM} />
          <ellipse cx="134" cy="224" rx="11" ry="6" fill={CREAM} />

          {/* 耳朵 */}
          <g transform={`rotate(${-earTwitch} 68 72)`}>
            <path d="M44 86 L 38 18 L 92 52 Z" fill={FUR} />
            <path d="M52 74 L 48 34 L 80 56 Z" fill={EAR_INNER} />
          </g>
          <g transform={`rotate(${earTwitch} 152 72)`}>
            <path d="M176 86 L 182 18 L 128 52 Z" fill={FUR} />
            <path d="M168 74 L 172 34 L 140 56 Z" fill={EAR_INNER} />
          </g>

          {/* 脑袋 */}
          <path
            d="M42 112 C 42 70 72 48 110 48 C 148 48 178 70 178 112 C 178 150 148 168 110 168 C 72 168 42 150 42 112 Z"
            fill={FUR}
          />
          {/* 脸颊白毛 */}
          <path
            d="M48 118 C 58 138 80 140 96 128 C 104 122 104 118 110 118 C 116 118 116 122 124 128 C 140 140 162 138 172 118 C 168 152 142 170 110 170 C 78 170 52 152 48 118 Z"
            fill={CREAM}
          />
          <ellipse cx="84" cy="104" rx="22" ry="18" fill={CREAM} opacity="0.55" />
          <ellipse cx="136" cy="104" rx="22" ry="18" fill={CREAM} opacity="0.55" />

          {/* 眼睛 */}
          <g
            transform={`translate(0 ${(1 - blink) * 2}) scale(1 ${blink})`}
            style={{transformOrigin: '110px 100px'}}
          >
            <ellipse cx="82" cy="100" rx="9" ry="11" fill={DARK} />
            <ellipse cx="138" cy="100" rx="9" ry="11" fill={DARK} />
            <circle cx="85" cy="96" r="3.2" fill="#fff" />
            <circle cx="141" cy="96" r="3.2" fill="#fff" />
            <circle cx="79" cy="105" r="1.6" fill="#fff" opacity="0.8" />
            <circle cx="135" cy="105" r="1.6" fill="#fff" opacity="0.8" />
          </g>

          {/* 腮红 */}
          <ellipse cx="62" cy="122" rx="11" ry="7" fill={BLUSH} opacity="0.75" />
          <ellipse cx="158" cy="122" rx="11" ry="7" fill={BLUSH} opacity="0.75" />

          {/* 鼻子 + 嘴 */}
          <ellipse cx="110" cy="118" rx="8" ry="6" fill={DARK} />
          <ellipse cx="108" cy="116.5" rx="2.2" ry="1.5" fill="#fff" opacity="0.55" />
          {active ? (
            <g>
              <ellipse
                cx="110"
                cy={134 + talking * 4}
                rx={8 + talking * 3}
                ry={3 + talking * 7}
                fill={DARK}
              />
              <ellipse
                cx="110"
                cy={137 + talking * 5}
                rx={4 + talking * 2}
                ry={1.5 + talking * 3.5}
                fill="#E4572E"
              />
            </g>
          ) : (
            <path
              d="M110 124 C 110 132 102 136 94 133 M110 124 C 110 132 118 136 126 133"
              stroke={DARK}
              strokeWidth="3"
              strokeLinecap="round"
            />
          )}
        </svg>
      </div>
    </>
  );
};
