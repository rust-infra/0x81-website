import { useSyncExternalStore } from 'react';
import { AccessibilityInfo, LayoutAnimation, Platform, UIManager } from 'react-native';

let reduceMotionEnabled = false;
let started = false;
const listeners = new Set<() => void>();

function notify() {
  listeners.forEach((listener) => listener());
}

function setReduceMotionEnabled(value: boolean) {
  if (value === reduceMotionEnabled) return;
  reduceMotionEnabled = value;
  notify();
}

function start() {
  if (started) return;
  started = true;
  AccessibilityInfo.isReduceMotionEnabled()
    .then(setReduceMotionEnabled)
    .catch(() => undefined);
  AccessibilityInfo.addEventListener?.('reduceMotionChanged', setReduceMotionEnabled);
}

function subscribe(listener: () => void) {
  start();
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

function getSnapshot() {
  return reduceMotionEnabled;
}

/** 统一的「减少动态效果」开关；所有过渡都应在开启时退化为直接切换。 */
export function useReducedMotion(): boolean {
  return useSyncExternalStore(subscribe, getSnapshot, getSnapshot);
}

let androidLayoutAnimationReady = false;

function ensureLayoutAnimation() {
  if (Platform.OS !== 'android' || androidLayoutAnimationReady) return;
  androidLayoutAnimationReady = true;
  UIManager.setLayoutAnimationEnabledExperimental?.(true);
}

/** 给下一次布局变化加一层轻量淡入/位移过渡（折叠、删除、切换模式）。 */
export function animateNextLayout(reduceMotion: boolean, duration = 220) {
  if (reduceMotion) return;
  ensureLayoutAnimation();
  LayoutAnimation.configureNext({
    duration,
    create: {
      type: LayoutAnimation.Types.easeInEaseOut,
      property: LayoutAnimation.Properties.opacity,
    },
    update: { type: LayoutAnimation.Types.easeInEaseOut },
    delete: {
      type: LayoutAnimation.Types.easeInEaseOut,
      property: LayoutAnimation.Properties.opacity,
    },
  });
}
