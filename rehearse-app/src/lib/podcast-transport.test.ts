import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  nextTransportVisibility,
  type TransportVisibilityInput,
} from './podcast-transport';

function decide(overrides: Partial<TransportVisibilityInput>) {
  return nextTransportVisibility({
    playing: false,
    autoplay: true,
    manualPinned: false,
    userPinned: false,
    started: true,
    ...overrides,
  });
}

test('播放条：用户手动收起后，暂停不会把它重新展开', () => {
  assert.equal(decide({ playing: false, userPinned: true }), null);
});

test('播放条：用户手动收起后，继续播放也不会被自动逻辑改写', () => {
  assert.equal(decide({ playing: true, userPinned: true }), null);
});

test('播放条：暂停且有播放历史时展开控制', () => {
  assert.equal(decide({ playing: false }), 'show');
});

test('播放条：从未播放过时保持初始状态', () => {
  assert.equal(decide({ playing: false, started: false }), null);
});

test('播放条：自动连播时收起控制', () => {
  assert.equal(decide({ playing: true }), 'hide');
});

test('播放条：手动播放时展开控制', () => {
  assert.equal(decide({ playing: true, manualPinned: true }), 'show');
});

test('播放条：关闭自动连播后保持展开', () => {
  assert.equal(decide({ playing: true, autoplay: false }), 'show');
});
