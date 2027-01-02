import React from 'react';
import {Composition} from 'remotion';
import {PortraitPromo} from './PortraitPromo';
import {FoxIntro, FOX_INTRO_SECONDS} from './FoxIntro';
import {PlaceholderScreen} from './components/PlaceholderScreen';
import {FPS, HEIGHT, WIDTH} from './theme';
import type {PromoProps} from './types';

const TOTAL_SECONDS = 30.0;

export const defaultProps: PromoProps = {
  brand: 'InkSpeak',
  badge: 'AI English Speaking Coach',

  // 多场景时间线：首页 → 学习卡片（真机录屏 + Edge 朗读）→ 4 个功能页 → 片尾品牌卡
  clips: [
    {
      id: 'home',
      image: 'screens/home.png',
      start: 0,
      end: 2.4,
      badge: 'Home',
      tilt: -4,
    },
    {
      id: 'study',
      recording: 'recordings/study.mp4',
      timeline: 'recordings/study.timeline.json',
      start: 2.4,
      end: 16.4,
      recordingStart: 2.4,
      badge: 'Study Cards',
      tilt: 0,
    },
    {
      id: 'settings',
      image: 'screens/settings.png',
      start: 16.4,
      end: 18.2,
      badge: 'Voice Settings',
      tilt: -6,
    },
    {
      id: 'coach',
      image: 'screens/coach.png',
      start: 18.2,
      end: 21.35,
      badge: 'AI Coach',
      tilt: 6,
    },
    {
      id: 'podcast',
      image: 'screens/podcast.png',
      start: 21.35,
      end: 25.05,
      badge: 'Podcast',
      tilt: -6,
    },
    {
      id: 'stats',
      image: 'screens/stats.png',
      start: 25.05,
      end: 26.85,
      badge: 'Stats',
      tilt: 6,
    },
  ],

  captions: [
    {
      start: 0.42,
      end: 2.35,
      tag: 'InkSpeak · 10 minutes a day',
      title: 'Start with 10 minutes today',
      highlight: '10 minutes',
      subtitle: '7 / 10 reviewed today · 3 words due',
    },
    {
      start: 2.55,
      end: 4.35,
      tag: '01 · Tap to listen',
      title: 'Listen first, then speak',
      highlight: 'Listen first',
      subtitle: 'Auto-read on the card front · Edge English voice',
    },
    {
      start: 4.45,
      end: 7.7,
      tag: '02 · Flip for examples',
      title: 'Flip it into real examples',
      highlight: 'real examples',
      subtitle: 'Concurrency is hard to reason about.',
    },
    {
      start: 7.8,
      end: 14.55,
      tag: '03 · Spaced review',
      title: 'Rate it, it schedules itself',
      highlight: 'schedules itself',
      subtitle: 'Good / Easy → the next review is planned for you',
    },
    {
      start: 14.65,
      end: 16.35,
      tag: 'Done',
      title: 'Three cards in one go',
      highlight: 'in one go',
      subtitle: 'Review complete · 100% accuracy',
    },
    {
      start: 16.6,
      end: 18.05,
      tag: '04 · Voice settings',
      title: 'Edge English voice',
      highlight: 'Edge',
      subtitle: 'Aliyun / Edge / Google / ElevenLabs — switch anytime',
    },
    {
      start: 18.45,
      end: 21.2,
      tag: '05 · AI Coach',
      title: 'AI interviewer & workplace talk',
      highlight: 'AI interviewer',
      subtitle: 'Morning! How is the feature going?',
    },
    {
      start: 21.6,
      end: 24.95,
      tag: '06 · Podcast',
      title: 'Listen to dialogues like a radio show',
      highlight: 'radio show',
      subtitle: "Hi, I'm Alex. Welcome to the team.",
    },
    {
      start: 25.25,
      end: 26.75,
      tag: '07 · Stats',
      title: '30 days in a row, visible progress',
      highlight: '30 days',
      subtitle: '42 words total · 85% accuracy this week',
    },
  ],

  callouts: [
    {start: 2.95, end: 4.35, text: 'Edge English voice', side: 'right', y: 540},
    {start: 8.1, end: 14.3, text: 'Auto-scheduled review', side: 'left', y: 575},
    {start: 14.9, end: 16.3, text: 'Review complete', side: 'right', y: 590},
    {start: 16.6, end: 18.05, text: 'Aria English voice', side: 'left', y: 690},
    {start: 18.45, end: 21.2, text: 'Resume → mock interview', side: 'right', y: 620},
    {start: 21.6, end: 24.95, text: '91 min continuous play', side: 'left', y: 620},
    {start: 25.3, end: 26.75, text: '30-day streak', side: 'right', y: 620},
  ],

  endCard: {
    start: 26.85,
    title: 'InkSpeak',
    tagline: 'Listen first, before you speak.',
    features: ['Word cards', 'AI Coach', 'Podcast', 'Edge voice'],
    footnote: '10 minutes a day · make English muscle memory',
  },

  // 小狐狸每句换一个停靠点，左右错落着蹦来蹦去（x/y 为脚底坐标）
  mascotLines: [
    {start: 0.55, end: 2.25, text: '10 minutes a day!', x: 945, y: 1175, action: 'jump', flip: true},
    {start: 2.75, end: 4.2, text: 'Listen first!', x: 150, y: 1150, action: 'wave'},
    {start: 4.65, end: 6.6, text: 'Read the example!', x: 945, y: 1140, action: 'point', flip: true},
    {start: 8.0, end: 14.35, text: "I'll plan the review!", x: 945, y: 1210, action: 'jump', flip: true},
    {start: 14.9, end: 16.25, text: 'Three cards done!', x: 150, y: 1180, action: 'spin'},
    {start: 16.65, end: 18.0, text: 'Edge voice, Aria!', x: 955, y: 1205, action: 'wave', flip: true},
    {start: 18.45, end: 21.15, text: 'Tell me about it!', x: 150, y: 1205, action: 'point'},
    {start: 21.65, end: 24.85, text: 'Press play!', x: 945, y: 1205, action: 'jump', flip: true},
    {start: 25.3, end: 26.7, text: '30-day streak!', x: 150, y: 1180, action: 'spin'},
    {start: 27.2, end: 29.9, text: 'You did it!', x: 190, y: 1310, action: 'wave'},
  ],

  voiceover: 'audio/voiceover.json',
  audio: 'audio/bgm.wav',
  showTouches: true,
  showFrame: true,
};

/** 内置假录屏：9:19.5 的手机屏幕比例，用来在拿不到真实模拟器录屏时走通视频管线 */
const MockRecording: React.FC = () => {
  return <PlaceholderScreen progress={1} />;
};

export const RemotionRoot: React.FC = () => {
  return (
    <>
      <Composition
        id="PortraitPromo"
        component={PortraitPromo}
        durationInFrames={Math.round(TOTAL_SECONDS * FPS)}
        fps={FPS}
        width={WIDTH}
        height={HEIGHT}
        defaultProps={defaultProps}
      />
      <Composition
        id="FoxIntro"
        component={FoxIntro}
        durationInFrames={Math.round(FOX_INTRO_SECONDS * FPS)}
        fps={FPS}
        width={WIDTH}
        height={HEIGHT}
      />
      <Composition
        id="MockRecording"
        component={MockRecording}
        durationInFrames={12 * FPS}
        fps={FPS}
        width={450}
        height={975}
      />
    </>
  );
};
