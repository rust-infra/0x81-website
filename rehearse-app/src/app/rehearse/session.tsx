import { useLocalSearchParams, useRouter } from 'expo-router';
import { usePreventRemove } from 'expo-router/build/react-navigation/core';
import {
  requestRecordingPermissionsAsync,
  setAudioModeAsync,
  useAudioRecorder,
} from 'expo-audio';
import {
  memo,
  useCallback,
  useEffect,
  useMemo,
  useReducer,
  useRef,
  useState,
  type ReactNode,
} from 'react';
import {
  Animated,
  Easing,
  Keyboard,
  KeyboardAvoidingView,
  Linking,
  PanResponder,
  Platform,
  ScrollView,
  StyleSheet,
  Text,
  TextInput,
  Vibration,
  View,
  type StyleProp,
  type ViewStyle,
} from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import { BackButton } from '../../components/AppHeader';
import { MotionPressable } from '../../components/MotionPressable';
import { CoachAvatar } from '../../components/rehearse/CoachAvatar';
import { CoachGlyph, PrimaryButton, SecondaryButton } from '../../components/rehearse/CoachUi';
import { EndSessionSheet } from '../../components/rehearse/EndSessionSheet';
import { InlineFeedback } from '../../components/rehearse/InlineFeedback';
import { NextLinesPanel } from '../../components/rehearse/NextLinesPanel';
import { ApiError } from '../../lib/api-error';
import { CLOUD_RECORDING_OPTIONS, readRecordingBase64 } from '../../lib/rehearse-recorder';
import { ENGLISH_SCENARIOS } from '../../lib/english-learning-data';
import { getCoachQuota, listCoachScenarios, postCoachTurn } from '../../lib/rehearse-api-runtime';
import {
  appendHistory,
  buildInterviewProfilePayload,
  createTurnRequestGate,
  filterNextLines,
  hasUserTurn,
  initialSession,
  latestFeedbackTurnIndex,
  latestNextLines,
  matchNextLine,
  newTurnId,
  prepareHistoryForTurn,
  restorableDraft,
  sessionReducer,
  turnLimitReached,
  wireHistory,
  type SessionTurn,
} from '../../lib/rehearse-session';
import {
  clearSessionDraft,
  loadCustomScenarios,
  loadInterviewProfiles,
  loadRehearsePrefs,
  loadSessionDraft,
  saveSessionDraft,
} from '../../lib/rehearse-storage';
import type {
  CoachExpression,
  CoachScenario,
  CoachSessionDraft,
  MaterialContext,
  MaterialKind,
} from '../../lib/rehearse-types';
import { useI18n } from '../../lib/i18n';
import { animateNextLayout, useReducedMotion } from '../../lib/motion';
import { getSpeechSettings, speak, stopSpeaking } from '../../lib/speech';
import { transcribeWithGoogleCloud } from '../../lib/rehearse-stt-google-cloud';
import { transcribeWithGemini } from '../../lib/rehearse-stt-cloud';
import { startListening, sttLocaleFor, type SttSession } from '../../lib/rehearse-stt';
import {
  formatRecordingDuration,
  joinTranscriptSegments,
  resolveHoldGestureZone,
  resolveHoldReleaseAction,
  resolveIdleTrailingControl,
  shouldAutoLockHold,
  type HoldGestureZone,
} from '../../lib/rehearse-voice-gesture';
import { getHomeColors } from '../../lib/cozy-theme';
import { useTheme } from '../../lib/theme-context';
import { useToast } from '../../lib/toast';

function hapticTick(kind: 'light' | 'warn', reduceMotion: boolean) {
  if (reduceMotion) return;
  const ms = kind === 'warn' ? 18 : 10;
  try {
    if (Platform.OS === 'android') {
      Vibration.vibrate(ms);
    } else if (Platform.OS === 'ios') {
      // React Native 的 iOS Vibration 不支持自定义时长，但仍是可用的触觉反馈；
      // 这里不再引入额外原生依赖，保持免提手势的反馈在 iOS 真机上生效。
      Vibration.vibrate();
    } else if (Platform.OS === 'web' && typeof navigator !== 'undefined') {
      navigator.vibrate?.(ms);
    }
  } catch {
    // 设备不支持震动时静默降级。
  }
}

const COMMON_STT_HINTS = [
  'API',
  'UI',
  'PR',
  'pull request',
  'code review',
  'standup',
  'blocker',
  'rollback',
  'latency',
  'throughput',
  'deployment',
  'incident',
  'customer impact',
  'trade-off',
  'migration',
];

function scenarioSttHints(scenario: CoachScenario): string[] {
  return [
    ...COMMON_STT_HINTS,
    scenario.persona.name,
    scenario.persona.role,
    ...scenario.focus_points,
    ...(scenario.opening_next_lines ?? []).map((line) => line.text),
  ];
}

/**
 * 英语学习场景按原对话推进：history 里已有几句教练台词，就取脚本里的下一句。
 * 返回的 nextUserLine 是这句之后用户要说的原文，用来替换模型自编的推荐语。
 */
function scriptedTurnsFor(
  scenario: CoachScenario,
  history: SessionTurn[]
): { reply?: string; nextUserLine?: string } {
  const dialogue = scenario.dialogue;
  if (!dialogue?.length) return {};
  const coachCount = history.filter((turn) => turn.role === 'coach').length;
  let seen = 0;
  let replyIndex = -1;
  for (let i = 0; i < dialogue.length; i += 1) {
    if (dialogue[i].role !== 'coach') continue;
    if (seen === coachCount) {
      replyIndex = i;
      break;
    }
    seen += 1;
  }
  if (replyIndex < 0) return {};
  const reply = dialogue[replyIndex]?.content;
  const nextUserLine = dialogue.slice(replyIndex + 1).find((turn) => turn.role === 'user')?.content;
  return { reply, nextUserLine };
}

/**
 * 消息列表（单独抽出来 memo 化）。
 *
 * 为什么要拆：会话页上还有几个**高频变化**的状态 —— 输入框每一键、STT 实时识别
 * 文本、麦克风音量采样。它们原本和消息列表在同一个组件里，于是每次变化都会让整列
 * 气泡跟着重渲染/重挂载，看上去就是"一闪一闪"。这里只依赖真正影响列表的 props，
 * 再配合稳定的 turn.id 做 key，列表就不再被无关状态牵着走。
 *
 * 注意：`onSpeakText` 必须由页面用 useCallback 固定引用，否则 memo 会被击穿。
 */
function MessageEnter({
  animateIn,
  reduceMotion,
  style,
  children,
}: {
  animateIn: boolean;
  reduceMotion: boolean;
  style: StyleProp<ViewStyle>;
  children: ReactNode;
}) {
  const progress = useRef(new Animated.Value(animateIn ? 0 : 1)).current;

  useEffect(() => {
    if (!animateIn || reduceMotion) {
      progress.setValue(1);
      return;
    }
    progress.setValue(0);
    Animated.timing(progress, {
      toValue: 1,
      duration: 240,
      easing: Easing.out(Easing.cubic),
      useNativeDriver: true,
    }).start();
  }, [animateIn, progress, reduceMotion]);

  return (
    <Animated.View
      style={[
        style,
        {
          opacity: progress,
          transform: [
            {
              translateY: progress.interpolate({
                inputRange: [0, 1],
                outputRange: [10, 0],
              }),
            },
            {
              scale: progress.interpolate({
                inputRange: [0, 1],
                outputRange: [0.985, 1],
              }),
            },
          ],
        },
      ]}
    >
      {children}
    </Animated.View>
  );
}

const Messages = memo(function Messages({
  history,
  showFeedback,
  showNextLines,
  personaInitial,
  reduceMotion,
  onSpeakText,
  onUseLine,
}: {
  history: SessionTurn[];
  showFeedback: boolean;
  showNextLines: boolean;
  personaInitial: string;
  reduceMotion: boolean;
  onSpeakText: (text: string) => void;
  onUseLine: (text: string) => void;
}) {
  const { theme } = useTheme();
  const c = theme.colors;
  const cozy = getHomeColors(theme.name);
  const { t } = useI18n();
  const previousLengthRef = useRef(history.length);
  const firstNewIndex = previousLengthRef.current;
  useEffect(() => {
    previousLengthRef.current = history.length;
  }, [history.length]);
  // 推荐语属于「最新一条教练回复」：按角色找最后一条，而不是只看列表末尾 ——
  // 用户刚说完、教练还在思考时，末尾是用户消息，但推荐语仍应挂在上一条回复上。
  const lastCoachIndex = history.reduce(
    (found, turn, index) => (turn.role === 'coach' ? index : found),
    -1
  );
  const lastFeedbackIndex = latestFeedbackTurnIndex(history);
  return (
    <>
            {history.map((turn, index) => {
              const isUser = turn.role === 'user';
              const latestCoach = !isUser && index === lastCoachIndex;
              const turnFeedback =
                isUser && showFeedback ? turn.feedback ?? null : null;
              // 连续同角色的消息贴紧，换角色时多留白：让「一问一答」在视觉上成组，
              // 头像也只出现在每一组的头一条（主流聊天应用的做法）。
              const previous = history[index - 1];
              const startsTurn = !previous || previous.role !== turn.role;
              const showAvatar = !isUser && startsTurn;
              return (
                <MessageEnter
                  key={turn.id ?? `${turn.role}-${index}`}
                  animateIn={index >= firstNewIndex}
                  reduceMotion={reduceMotion}
                  style={[
                    styles.messageRow,
                    isUser ? styles.messageRowUser : styles.messageRowCoach,
                    // 并进推荐语后这张卡变高：头像跟着贴底会像是另一块，
                    // 所以这一行改成顶部对齐，头像与回复首行齐平。
                    latestCoach && showNextLines ? styles.messageRowTop : null,
                    !showAvatar && !isUser ? styles.messageRowIndent : null,
                    index === 0 ? null : startsTurn ? styles.turnGap : styles.sameRoleGap,
                  ]}
                >
                  {showAvatar ? (
                    <View style={[styles.messageAvatar, { backgroundColor: cozy.skySoft }]}>
                      <Text style={{ color: cozy.skyDeep, fontWeight: '900', fontSize: 11 }}>
                        {personaInitial}
                      </Text>
                    </View>
                  ) : null}
                  <View
                    style={[
                      styles.messageBubble,
                      isUser ? styles.userBubble : styles.coachBubble,
                      {
                        backgroundColor: isUser ? cozy.accentSoft : c.studyCard,
                        borderColor: isUser ? `${cozy.accent}2E` : c.border,
                      },
                    ]}
                  >
                    <Text selectable style={[styles.messageText, { color: c.studyText }]}>
                      {turn.content}
                    </Text>
                    {turn.matchedSuggestion ? (
                      <View style={[styles.matchedSuggestion, { backgroundColor: c.inputBg }]}>
                        <CoachGlyph name="chat" color={c.accent} size={12} />
                        <View style={styles.matchedSuggestionText}>
                          <Text style={[styles.matchedSuggestionLabel, { color: c.accent }]}>
                            {t('coachUsedSuggestion')}
                          </Text>
                          <Text selectable style={[styles.messageText, { color: c.studyText }]}>
                            {turn.matchedSuggestion.text}
                          </Text>
                          {turn.matchedSuggestion.translation ? (
                            <Text selectable style={[styles.messageZh, { color: c.studyMuted }]}>
                              {turn.matchedSuggestion.translation}
                            </Text>
                          ) : null}
                        </View>
                      </View>
                    ) : null}
                    {turn.contentZh ? (
                      <Text selectable style={[styles.messageZh, { color: c.studyMuted }]}>
                        {turn.contentZh}
                      </Text>
                    ) : null}
                    {turnFeedback ? (
                      <InlineFeedback
                        feedback={turnFeedback}
                        defaultOpen={index === lastFeedbackIndex}
                        onSpeak={(text) => void onSpeakText(text)}
                      />
                    ) : null}
                    {latestCoach ? (
                      <MotionPressable
                        accessibilityRole="button"
                        accessibilityLabel={t('coachReplayLast')}
                        hitSlop={8}
                        onPress={() => void onSpeakText(turn.content)}
                        style={[
                          styles.bubbleReplay,
                          { borderColor: c.border, backgroundColor: cozy.chipBg },
                        ]}
                      >
                        <CoachGlyph name="speaker" color={c.inkLight} size={13} />
                        <Text style={{ color: c.inkLight, fontSize: 10.5 }}>
                          {t('coachReplay')}
                        </Text>
                      </MotionPressable>
                    ) : null}
                    {/* 推荐语并进同一条回复的卡片里：被回复的是这一句，分成两张卡会像两条消息。
                        最新一条默认展开；旧卡只留一行折叠入口，点开还能回看当时的推荐语。 */}
                    {showNextLines && (turn.nextLines?.length ?? 0) > 0 ? (
                      <NextLinesPanel
                        embedded
                        lines={turn.nextLines ?? []}
                        defaultOpen={latestCoach}
                        onSpeak={(text) => void onSpeakText(text)}
                        onUseLine={onUseLine}
                      />
                    ) : null}
                  </View>
                </MessageEnter>
              );
            })}
    </>
  );
});

function ThinkingDots({ color, reduceMotion }: { color: string; reduceMotion: boolean }) {
  const progress = useRef([
    new Animated.Value(0),
    new Animated.Value(0),
    new Animated.Value(0),
  ]).current;
  useEffect(() => {
    if (reduceMotion) {
      progress.forEach((value) => value.setValue(0.65));
      return;
    }
    const animations = progress.map((value, index) =>
      Animated.loop(
        Animated.sequence([
          Animated.delay(index * 110),
          Animated.timing(value, {
            toValue: 1,
            duration: 420,
            easing: Easing.inOut(Easing.quad),
            useNativeDriver: true,
          }),
          Animated.timing(value, {
            toValue: 0,
            duration: 420,
            easing: Easing.inOut(Easing.quad),
            useNativeDriver: true,
          }),
          Animated.delay((2 - index) * 110),
        ])
      )
    );
    animations.forEach((animation) => animation.start());
    return () => animations.forEach((animation) => animation.stop());
  }, [progress, reduceMotion]);

  return (
    <View style={styles.thinkingDots}>
      {progress.map((value, dot) => (
        <Animated.View
          key={dot}
          style={[
            styles.thinkingDot,
            {
              backgroundColor: color,
              opacity: value.interpolate({
                inputRange: [0, 1],
                outputRange: [0.4, 1],
              }),
              transform: [
                {
                  translateY: value.interpolate({
                    inputRange: [0, 1],
                    outputRange: [1, -3],
                  }),
                },
              ],
            },
          ]}
        />
      ))}
    </View>
  );
}

interface TurnErrorState {
  message: string;
  status?: number;
}

type VoiceCompletionOutcome = 'cancel' | 'send' | 'edit';
type PendingVoiceRelease = 'none' | 'cancel' | 'too-short' | 'lock' | 'send' | 'edit';

interface CoachSttConfig {
  provider: 'system' | 'google-cloud' | 'gemini';
  apiKey: string;
  model: string;
  serviceAccountJson: string;
  projectId: string;
  location: string;
  recognizer: string;
  languageCode: string;
}

export default function CoachSessionScreen() {
  const params = useLocalSearchParams<{
    scenarioId?: string;
    source?: string;
    interviewKind?: string;
    profile?: string;
  }>();
  const router = useRouter();
  const { t, lang } = useI18n();
  const reduceMotion = useReducedMotion();
  useEffect(() => {
    mountedRef.current = true;
    return () => {
      mountedRef.current = false;
    };
  }, []);
  const { theme } = useTheme();
  const toast = useToast();
  const c = theme.colors;
  const cozy = getHomeColors(theme.name);
  const [scenario, setScenario] = useState<CoachScenario | null>(null);
  const [session, dispatch] = useReducer(sessionReducer, initialSession);
  const [history, setHistory] = useState<SessionTurn[]>([]);
  const [input, setInput] = useState('');
  const [pendingRetryText, setPendingRetryText] = useState('');
  const [turnError, setTurnError] = useState<TurnErrorState | null>(null);
  const [mode, setMode] = useState<'feedback' | 'immersion'>(
    params.interviewKind ? 'immersion' : 'feedback'
  );
  const [quotaRemaining, setQuotaRemaining] = useState<number | null | undefined>();
  const [showEnd, setShowEnd] = useState(false);
  const [turnIndex, setTurnIndex] = useState(0);
  const [limitReached, setLimitReached] = useState(false);
  const [autoPlay, setAutoPlay] = useState(true);
  const [startedAt, setStartedAt] = useState(() => Date.now());
  const [volume, setVolume] = useState(0);
  const sttRef = useRef<SttSession | null>(null);
  const inputRef = useRef<TextInput | null>(null);
  const chatRef = useRef<ScrollView | null>(null);
  const shouldScrollRef = useRef(true);
  const [exitMode, setExitMode] = useState<'summary' | 'discard' | 'pause' | null>(null);
  const finishedRef = useRef(false);
  const [hydratedInterview, setHydratedInterview] = useState<{
    kind?: MaterialKind | 'resume_job';
    profile?: string;
  }>({});
  const [keyboardOpen, setKeyboardOpen] = useState(false);
  const [inputFocused, setInputFocused] = useState(false);
  const [startingMic, setStartingMic] = useState(false);
  const [transcribing, setTranscribing] = useState(false);
  const [isSpeakingTts, setIsSpeakingTts] = useState(false);
  const [isHoldingMic, setIsHoldingMic] = useState(false);
  const [voiceLocked, setVoiceLocked] = useState(false);
  const [gestureZone, setGestureZone] = useState<HoldGestureZone>('none');
  const [recordingElapsedMs, setRecordingElapsedMs] = useState(0);
  const [sttConfig, setSttConfig] = useState<CoachSttConfig>({
    provider: 'system',
    apiKey: '',
    model: 'gemini-3.8-flash',
    serviceAccountJson: '',
    projectId: '',
    location: 'us-central1',
    recognizer: '_',
    languageCode: 'en-US',
  });
  const [micPermissionDenied, setMicPermissionDenied] = useState(false);
  const rawInterviewKind = params.interviewKind || hydratedInterview.kind;
  const effectiveInterviewKind: MaterialKind | 'resume_job' | undefined =
    rawInterviewKind === 'resume' ||
    rawInterviewKind === 'job' ||
    rawInterviewKind === 'resume_job'
      ? rawInterviewKind
      : undefined;
  const effectiveProfile = params.profile || hydratedInterview.profile;

  const hasConversation = hasUserTurn(history);
  const [turnGate] = useState(() => createTurnRequestGate());
  const pendingUserTurnIdRef = useRef<string | null>(null);
  const pendingUserTurnTextRef = useRef('');
  const historyBeforeTurnRef = useRef<SessionTurn[]>([]);
  const sttStartSeqRef = useRef(0);
  const sttStartingRef = useRef(false);
  const cloudRecordingRef = useRef(false);
  /** 按住说话 / 免提锁定的实时引用：供 PanResponder 与异步 STT 回调同步读写，不吃旧闭包。 */
  const holdStartRef = useRef(0);
  const isHoldingMicRef = useRef(false);
  const voiceLockedRef = useRef(false);
  const lockedDuringHoldRef = useRef(false);
  const gestureZoneRef = useRef<HoldGestureZone>('none');
  const pendingReleaseRef = useRef<PendingVoiceRelease>('none');
  const recordingStartedAtRef = useRef(0);
  const initialDraftBeforeVoiceRef = useRef('');
  const spokenPrefixRef = useRef('');
  const spokenInterimRef = useRef('');
  const segmentRestartTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const segmentStartedAtRef = useRef(0);
  const fastSegmentEndsRef = useRef(0);
  const immersionHintShownRef = useRef(false);
  /** 录音器已经 prepare 过（在录，或录完待停止）—— 决定 stop 到底该不该调。 */
  const recorderArmedRef = useRef(false);
  const mountedRef = useRef(true);
  const audioRecorder = useAudioRecorder(CLOUD_RECORDING_OPTIONS);

  /**
   * 停止录音的唯一入口。
   *
   * expo-audio 的 `stop()` 在「没在录」或「shared object 已经随卸载释放」时会 reject
   * （`Cannot use shared object that was already released`）。页面里原本有 4 处
   * fire-and-forget 的 stop（卸载、退出、放弃、取消启动），它们都不做状态判断，
   * 于是日志里持续刷未捕获的 promise rejection。收成一个幂等入口：
   * 只在确实 prepare 过时调一次，并吞掉「已经无法停止」。
   */
  const stopRecording = useCallback(async (): Promise<boolean> => {
    if (!recorderArmedRef.current) return false;
    recorderArmedRef.current = false;
    cloudRecordingRef.current = false;
    try {
      await audioRecorder.stop();
      return true;
    } catch {
      // 录音对象可能已经随卸载释放；此时没有可停止的会话。
      return false;
    }
  }, [audioRecorder]);

  const scenarioLoadIdRef = useRef<string | undefined>(undefined);
  /** 草稿读取完成前不要落盘，否则会用空历史覆盖掉还没恢复的草稿。 */
  const draftReadyRef = useRef(false);
  /** 本局是从草稿恢复的（决定默认练习模式不要覆盖草稿里的模式）。 */
  const restoredDraftRef = useRef<CoachSessionDraft | null>(null);

  useEffect(() => {
    let cancelled = false;
    void (async () => {
      const [presets, custom, draft] = await Promise.all([
        listCoachScenarios(lang).catch(() => []),
        loadCustomScenarios(),
        loadSessionDraft().catch(() => null),
      ]);
      if (cancelled) return;
      const found = [...presets, ...custom, ...ENGLISH_SCENARIOS].find(
        (item) => item.id === params.scenarioId
      );
      if (!found) return;
      setScenario(found);
      // Locale changes may refresh localized scenario metadata, but must not
      // replace the opening line/history of an active conversation.
      if (scenarioLoadIdRef.current !== params.scenarioId) {
        scenarioLoadIdRef.current = params.scenarioId;
        shouldScrollRef.current = true;
        // 重挂载/重开 App 后接着练：只有「同场景 + 未过期 + 已经说过话」的草稿才恢复，
        // 否则照常从开场白开始（开场白本身是随机变体，不该被旧草稿固定住）。
        const resume = restorableDraft(draft, params.scenarioId, Date.now());
        restoredDraftRef.current = resume;
        if (resume) {
          setHistory(resume.history);
          setTurnIndex(resume.turnIndex ?? 0);
          setMode(resume.mode ?? 'feedback');
          setStartedAt(resume.startedAt);
          setPendingRetryText(resume.pendingText ?? '');
          if (resume.interviewKind && !params.profile) {
            const profiles = await loadInterviewProfiles().catch(() => []);
            if (!cancelled) {
              setHydratedInterview({
                kind: resume.interviewKind,
                profile: buildInterviewProfilePayload(profiles, resume.interviewKind),
              });
            }
          }
          const scriptCoachLines = found.dialogue?.filter((turn) => turn.role === 'coach').length ?? 0;
          const scriptDone =
            scriptCoachLines > 0 &&
            resume.history.filter((turn) => turn.role === 'coach').length >= scriptCoachLines;
          setLimitReached(scriptDone || turnLimitReached(resume.turnIndex ?? 0, found.max_turns));
        } else {
          setPendingRetryText('');
          setLimitReached(false);
          setHistory([
            {
              id: newTurnId(),
              role: 'coach',
              content: found.opening_line,
              contentZh: found.opening_line_translation?.trim() || undefined,
              // 开场白也带上配套推荐语：第一句就要能照着说。
              nextLines: found.opening_next_lines ?? [],
            },
          ]);
        }
      }
      draftReadyRef.current = true;
    })();
    return () => {
      cancelled = true;
    };
  }, [lang, params.scenarioId]);

  useEffect(() => {
    void Promise.all([loadRehearsePrefs(), getSpeechSettings()])
      .then(([prefs, speech]) => {
        setAutoPlay(prefs.autoPlay);
        setSttConfig({
          provider:
            speech.sttProvider === 'google-cloud'
              ? 'google-cloud'
              : speech.sttProvider === 'gemini'
                ? 'gemini'
                : 'system',
          apiKey: speech.geminiApiKey?.trim() || '',
          model:
            speech.sttProvider === 'google-cloud'
              ? speech.googleCloudSttModel?.trim() || 'chirp_3'
              : speech.geminiSttModel?.trim() || 'gemini-3.8-flash',
          serviceAccountJson: speech.googleCloudServiceAccountJson?.trim() || '',
          projectId: speech.googleCloudProjectId?.trim() || '',
          location: speech.googleCloudLocation?.trim() || 'us-central1',
          recognizer: speech.googleCloudRecognizer?.trim() || '_',
          languageCode: prefs.accentPreference,
        });
        // 恢复草稿时以草稿里的模式为准，别被默认模式覆盖。
        if (!params.interviewKind && !restoredDraftRef.current) setMode(prefs.defaultMode);
      })
      .catch(() => undefined);
  }, [params.interviewKind]);

  /**
   * 会话进度落盘：重挂载（开发期刷新）、App 被系统回收、误退出后都能接着练。
   * 只有说过话的会话才值得存 —— 仅开场白等于还没开始。
   */
  useEffect(() => {
    if (!scenario || !draftReadyRef.current || exitMode) return;
    const trailing = history.at(-1);
    const pendingText =
      pendingRetryText.trim() || (trailing?.role === 'user' ? trailing.content : '');
    if (!hasUserTurn(history) && !pendingText) return;
    void saveSessionDraft({
      scenarioId: scenario.id,
      scenarioTitle: scenario.title,
      source: scenario.source,
      interviewKind: effectiveInterviewKind,
      history,
      pendingText: pendingText || undefined,
      turnIndex,
      mode,
      startedAt,
      savedAt: Date.now(),
    }).catch(() => undefined);
  }, [
    effectiveInterviewKind,
    exitMode,
    history,
    mode,
    pendingRetryText,
    scenario,
    startedAt,
    turnIndex,
  ]);

  useEffect(() => {
    void getCoachQuota()
      .then((quota) => setQuotaRemaining(quota.remaining))
      .catch(() => setQuotaRemaining(undefined));
  }, []);

  const clearSegmentRestartTimer = useCallback(() => {
    if (segmentRestartTimerRef.current) {
      clearTimeout(segmentRestartTimerRef.current);
      segmentRestartTimerRef.current = null;
    }
  }, []);

  const resetVoiceUiState = useCallback(() => {
    clearSegmentRestartTimer();
    isHoldingMicRef.current = false;
    voiceLockedRef.current = false;
    lockedDuringHoldRef.current = false;
    gestureZoneRef.current = 'none';
    pendingReleaseRef.current = 'none';
    setIsHoldingMic(false);
    setVoiceLocked(false);
    setGestureZone('none');
  }, [clearSegmentRestartTimer]);

  const silenceTts = useCallback(async () => {
    setIsSpeakingTts(false);
    await stopSpeaking();
  }, []);

  useEffect(
    () => () => {
      clearSegmentRestartTimer();
      turnGate.cancel();
      void stopRecording();
      sttRef.current?.abort();
      void silenceTts();
    },
    [clearSegmentRestartTimer, silenceTts, stopRecording, turnGate]
  );

  useEffect(() => {
    if (session.state !== 'listening') setVolume(0);
  }, [session.state]);

  const isRecordingActive =
    isHoldingMic || voiceLocked || session.state === 'listening' || startingMic;

  useEffect(() => {
    if (!isRecordingActive) {
      setRecordingElapsedMs(0);
      return;
    }
    if (!recordingStartedAtRef.current) {
      recordingStartedAtRef.current = Date.now();
    }
    const tick = () => {
      setRecordingElapsedMs(Math.max(0, Date.now() - recordingStartedAtRef.current));
    };
    tick();
    const interval = setInterval(tick, 250);
    return () => clearInterval(interval);
  }, [isRecordingActive]);

  /**
   * 麦克风音量只驱动头像，但它是**高频**回调：原来直接 setVolume，等于每次采样都把
   * 整个会话页（含全部气泡）重渲染一遍，观感就是聊天列表"一闪一闪"。
   * 这里做量化 + 阈值过滤，把更新频率压到肉眼够用的档位。
   */
  const onVolumeSample = useCallback((value: number) => {
    const quantized = Math.round(value / 1.5) * 1.5;
    setVolume((prev) => (Math.abs(quantized - prev) < 1.5 ? prev : quantized));
  }, []);

  usePreventRemove(!!scenario && hasConversation && !exitMode, () => {
    setShowEnd(true);
  });

  // useCallback 不是装饰：消息列表是 memo 的，回调每次换新引用会把它整片击穿，
  // 又回到"点一下、整列重渲染"的老路。
  const play = useCallback(
    async (text: string) => {
      if (!scenario || !text.trim()) return;
      const settings = await getSpeechSettings();
      setIsSpeakingTts(true);
      try {
        await speak(text, {
          language: scenario.language,
          voiceId:
            scenario.language === 'zh-CN'
              ? settings.speech_zh_voice
              : settings.speech_voice,
        });
      } finally {
        if (mountedRef.current) setIsSpeakingTts(false);
      }
    },
    [scenario]
  );

  const openKeyboardWithText = useCallback(
    (prefill?: string) => {
      clearSegmentRestartTimer();
      sttStartSeqRef.current += 1;
      sttStartingRef.current = false;
      resetVoiceUiState();
      setStartingMic(false);
      if (typeof prefill === 'string') {
        setInput(prefill);
      }
      setKeyboardOpen(true);
      setTimeout(() => inputRef.current?.focus(), 60);
    },
    [clearSegmentRestartTimer, resetVoiceUiState]
  );

  const handleUseSuggestedLine = useCallback(
    (text: string) => {
      void silenceTts();
      void stopRecording();
      sttRef.current?.abort();
      sttRef.current = null;
      dispatch({ type: 'STOP_LISTENING' });
      openKeyboardWithText(text);
    },
    [openKeyboardWithText, silenceTts, stopRecording]
  );

  const material = (): MaterialContext | undefined => {
    if (!effectiveInterviewKind || !effectiveProfile) return undefined;
    return { kind: effectiveInterviewKind, profile: effectiveProfile };
  };

  const cancelActiveTurn = (restoreInput: boolean) => {
    const request = turnGate.cancel();
    if (!request) return null;
    const pendingId = pendingUserTurnIdRef.current;
    const pendingText = pendingUserTurnTextRef.current;
    pendingUserTurnIdRef.current = null;
    pendingUserTurnTextRef.current = '';
    if (pendingId) {
      setHistory(historyBeforeTurnRef.current);
    }
    if (restoreInput && pendingText) setInput(pendingText);
    return request;
  };

  const submit = async (override?: string) => {
    if (!scenario || limitReached || turnGate.active()) return;
    const text = (override ?? input).trim();
    if (!text) return;
    if (pendingRetryText && text !== pendingRetryText) return;
    // 用键盘或建议直接发送时，正在进行的识别要作废：stop() 之后它还会送一次
    // 最终结果，不推进 seq 就会再提交一轮。
    clearSegmentRestartTimer();
    sttStartSeqRef.current += 1;
    sttRef.current?.stop();
    sttRef.current = null;
    resetVoiceUiState();
    setInput('');
    setTurnError(null);
    setPendingRetryText('');
    animateNextLayout(reduceMotion);
    const matchedSuggestion = matchNextLine(text, latestNextLines(history));
    const id = newTurnId();
    const request = turnGate.begin();
    if (!request) return;
    pendingUserTurnIdRef.current = id;
    pendingUserTurnTextRef.current = text;
    historyBeforeTurnRef.current = history;
    dispatch({ type: 'USER_SUBMIT', id, text });
    const requestHistory = prepareHistoryForTurn(history, text);
    const nextHistory = appendHistory(requestHistory, {
      id,
      role: 'user',
      content: text,
      matchedSuggestion,
    });
    const scripted = scriptedTurnsFor(scenario, history);
    shouldScrollRef.current = true;
    setHistory(nextHistory);
    await silenceTts();

    try {
      const response = await postCoachTurn(
        {
          scenario,
          scenario_id: scenario.source === 'preset' ? scenario.id : undefined,
          history: wireHistory(requestHistory),
          user_text: text,
          completed_turns: turnIndex,
          mode,
          language: scenario.language,
          material: material(),
          scripted_reply: scripted.reply,
        },
        request.controller.signal
      );
      if (!turnGate.isCurrent(request)) return;
      const turnFeedback = mode === 'immersion' ? null : response.feedback ?? null;
      const nextLines: CoachExpression[] = scenario.dialogue
        ? scripted.nextUserLine
          ? [{ text: scripted.nextUserLine, translation: '' }]
          : []
        : filterNextLines(response.next_lines ?? [], turnFeedback, response.reply);
      animateNextLayout(reduceMotion);
      setTurnIndex(response.turn_index);
      const scriptCoachLines = scenario.dialogue?.filter((turn) => turn.role === 'coach').length ?? 0;
      const scriptDone =
        scriptCoachLines > 0 &&
        history.filter((turn) => turn.role === 'coach').length + 1 >= scriptCoachLines;
      setLimitReached(
        scriptDone || response.limit_reached || turnLimitReached(response.turn_index, scenario.max_turns)
      );
      shouldScrollRef.current = true;
      const tagged = nextHistory.map((turn, index) =>
        index === nextHistory.length - 1
          ? { ...turn, feedback: turnFeedback, matchedSuggestion }
          : turn
      );
      setHistory(
        appendHistory(tagged, {
          id: newTurnId(),
          role: 'coach',
          content: response.reply,
          contentZh: response.reply_translation?.trim() || undefined,
          // 推荐语跟着这条回复走：之后它在列表里变成旧卡时，仍能看到当时的建议。
          nextLines,
        })
      );
      dispatch({ type: 'TURN_SUCCESS', id });
      turnGate.finish(request);
      pendingUserTurnIdRef.current = null;
      pendingUserTurnTextRef.current = '';
      if (autoPlay) await play(response.reply);
      dispatch({ type: 'START_LISTENING' });
      dispatch({ type: 'STOP_LISTENING' });
      void getCoachQuota()
        .then((quota) => setQuotaRemaining(quota.remaining))
        .catch(() => undefined);
      if (response.limit_reached) setShowEnd(true);
    } catch (err) {
      if (!turnGate.isCurrent(request)) return;
      turnGate.finish(request);
      pendingUserTurnIdRef.current = null;
      pendingUserTurnTextRef.current = '';
      const message = err instanceof Error ? err.message : String(err);
      const status = err instanceof ApiError ? err.status : undefined;
      setTurnError({ message, status });
      setPendingRetryText(text);
      shouldScrollRef.current = true;
      setHistory(historyBeforeTurnRef.current);
      dispatch({ type: 'TURN_ERROR', id, message });
    }
  };

  const startCloudRecording = async (): Promise<boolean> => {
    if (!scenario) return false;
    const configured =
      sttConfig.provider === 'google-cloud'
        ? !!sttConfig.serviceAccountJson
        : !!sttConfig.apiKey;
    if (!configured) {
      toast(
        sttConfig.provider === 'google-cloud'
          ? t('googleCloudKeyMissing')
          : t('geminiKeyMissing')
      );
      resetVoiceUiState();
      setKeyboardOpen(true);
      return false;
    }
    if (sttStartingRef.current || cloudRecordingRef.current || transcribing) return false;
    if (turnGate.active()) {
      cancelActiveTurn(false);
      setTurnError(null);
      dispatch({ type: 'RESET' });
    }

    await silenceTts();
    const startSeq = sttStartSeqRef.current + 1;
    sttStartSeqRef.current = startSeq;
    sttStartingRef.current = true;
    setStartingMic(true);
    try {
      const permission = await requestRecordingPermissionsAsync();
      if (!permission.granted) {
        setMicPermissionDenied(true);
        return false;
      }
      await setAudioModeAsync({
        allowsRecording: true,
        playsInSilentMode: true,
        interruptionMode: 'doNotMix',
      });
      await audioRecorder.prepareToRecordAsync(CLOUD_RECORDING_OPTIONS);
      recorderArmedRef.current = true;
      if (!mountedRef.current || startSeq !== sttStartSeqRef.current) {
        await stopRecording();
        return false;
      }
      audioRecorder.record();
      cloudRecordingRef.current = true;
      recordingStartedAtRef.current = Date.now();
      dispatch({ type: 'START_LISTENING' });
      hapticTick('light', reduceMotion);
      return true;
    } catch (error) {
      console.warn('[coach-stt] cloud recording start failed', error);
      toast(t('coachMicError'));
      return false;
    } finally {
      if (startSeq === sttStartSeqRef.current) {
        sttStartingRef.current = false;
        setStartingMic(false);
      }
    }
  };

  const stopCloudRecording = async (outcome: VoiceCompletionOutcome) => {
    if (!scenario || !cloudRecordingRef.current) return;
    const hints = scenarioSttHints(scenario);
    // 立刻置位：并发进来的第二次调用会在上面那行被判掉。
    cloudRecordingRef.current = false;
    const requestSeq = sttStartSeqRef.current;
    const shouldTranscribe = outcome !== 'cancel';
    setTranscribing(shouldTranscribe);
    try {
      await stopRecording();
      await setAudioModeAsync({
        allowsRecording: false,
        playsInSilentMode: true,
        interruptionMode: 'doNotMix',
      });
      if (!shouldTranscribe) {
        if (mountedRef.current) dispatch({ type: 'RESET' });
        return;
      }
      const uri = audioRecorder.uri;
      if (!uri) throw new Error('recording-uri-missing');
      const recording = await readRecordingBase64(uri);
      const languageCode = sttLocaleFor(sttConfig.languageCode);
      const result =
        sttConfig.provider === 'google-cloud'
          ? await transcribeWithGoogleCloud(
              { ...recording, languageCode },
              {
                serviceAccountJson: sttConfig.serviceAccountJson,
                projectId: sttConfig.projectId,
                location: sttConfig.location,
                model: sttConfig.model,
                recognizer: sttConfig.recognizer,
              }
            )
          : await transcribeWithGemini(
              { ...recording, languageCode, hints },
              { apiKey: sttConfig.apiKey, model: sttConfig.model }
            );
      if (!mountedRef.current || requestSeq !== sttStartSeqRef.current) return;
      dispatch({ type: 'STOP_LISTENING' });
      const merged = joinTranscriptSegments(initialDraftBeforeVoiceRef.current, result.text);
      if (outcome === 'edit') {
        openKeyboardWithText(merged);
        return;
      }
      await submit(merged);
    } catch (error) {
      if (!mountedRef.current || requestSeq !== sttStartSeqRef.current) return;
      console.warn('[coach-stt] cloud transcription failed', error);
      toast(
        sttConfig.provider === 'google-cloud'
          ? t('cloudTranscriptionFailed')
          : t('geminiTranscriptionFailed')
      );
      dispatch({ type: 'RESET' });
    } finally {
      if (mountedRef.current) setTranscribing(false);
    }
  };

  const launchSystemSegment = async (startSeq: number, isInitial: boolean): Promise<boolean> => {
    if (!scenario || !mountedRef.current || startSeq !== sttStartSeqRef.current) return false;
    if (isInitial) {
      sttStartingRef.current = true;
      setStartingMic(true);
    }
    try {
      const nextSession = await startListening(
        sttLocaleFor(sttConfig.languageCode),
        {
          onInterim: (text) => {
            if (startSeq !== sttStartSeqRef.current) return;
            spokenInterimRef.current = text;
            setInput(joinTranscriptSegments(spokenPrefixRef.current, text));
          },
          onFinal: (text) => {
            if (startSeq !== sttStartSeqRef.current) return;
            sttRef.current = null;
            const merged = joinTranscriptSegments(spokenPrefixRef.current, text);
            spokenPrefixRef.current = merged;
            spokenInterimRef.current = '';
            setInput(merged);

            const pending = pendingReleaseRef.current;
            if (pending === 'edit') {
              resetVoiceUiState();
              dispatch({ type: 'STOP_LISTENING' });
              openKeyboardWithText(merged);
              return;
            }
            if (pending === 'send' || (!isHoldingMicRef.current && !voiceLockedRef.current)) {
              resetVoiceUiState();
              dispatch({ type: 'STOP_LISTENING' });
              void submit(merged);
              return;
            }
            // 用户仍按住麦克风或处于免提锁定态（只是句间停顿换气）——无缝续接下一段识别。
            clearSegmentRestartTimer();
            segmentRestartTimerRef.current = setTimeout(() => {
              segmentRestartTimerRef.current = null;
              if (
                startSeq === sttStartSeqRef.current &&
                (isHoldingMicRef.current || voiceLockedRef.current)
              ) {
                void launchSystemSegment(startSeq, false);
              }
            }, 160);
          },
          onVolume: onVolumeSample,
          onError: (message) => {
            if (startSeq !== sttStartSeqRef.current) return;
            sttRef.current = null;
            // 免提长回答途中无声停顿可能触发系统的 no-speech：只要还在锁定/按住就静默续听。
            if (
              /no-speech|speech-timeout/i.test(message) &&
              (isHoldingMicRef.current || voiceLockedRef.current) &&
              pendingReleaseRef.current === 'none'
            ) {
              clearSegmentRestartTimer();
              segmentRestartTimerRef.current = setTimeout(() => {
                segmentRestartTimerRef.current = null;
                void launchSystemSegment(startSeq, false);
              }, 200);
              return;
            }
            resetVoiceUiState();
            dispatch({ type: 'RESET' });
            if (/not-allowed|permission|denied/i.test(message)) {
              setMicPermissionDenied(true);
            } else {
              console.warn('[coach-stt] native error', message);
              toast(t('coachMicError'));
            }
          },
          onEnd: () => {
            if (startSeq !== sttStartSeqRef.current) return;
            sttRef.current = null;
            const merged = joinTranscriptSegments(
              spokenPrefixRef.current,
              spokenInterimRef.current
            );
            spokenPrefixRef.current = merged;
            spokenInterimRef.current = '';

            const pending = pendingReleaseRef.current;
            if (pending === 'edit') {
              resetVoiceUiState();
              dispatch({ type: 'STOP_LISTENING' });
              openKeyboardWithText(merged);
              return;
            }
            if (pending === 'send') {
              resetVoiceUiState();
              dispatch({ type: 'STOP_LISTENING' });
              if (merged.trim()) void submit(merged);
              return;
            }
            if (isHoldingMicRef.current || voiceLockedRef.current) {
              const ranMs = Date.now() - segmentStartedAtRef.current;
              fastSegmentEndsRef.current = ranMs < 800 ? fastSegmentEndsRef.current + 1 : 0;
              if (fastSegmentEndsRef.current >= 3) {
                resetVoiceUiState();
                dispatch({ type: 'RESET' });
                toast(t('coachMicError'));
                return;
              }
              clearSegmentRestartTimer();
              segmentRestartTimerRef.current = setTimeout(() => {
                segmentRestartTimerRef.current = null;
                void launchSystemSegment(startSeq, false);
              }, 180);
              return;
            }
            resetVoiceUiState();
            dispatch({ type: 'STOP_LISTENING' });
          },
        },
        scenarioSttHints(scenario)
      );
      if (!mountedRef.current || startSeq !== sttStartSeqRef.current) {
        nextSession.abort();
        return false;
      }
      sttRef.current = nextSession;
      segmentStartedAtRef.current = Date.now();
      if (isInitial) {
        recordingStartedAtRef.current = Date.now();
        hapticTick('light', reduceMotion);
      }
      dispatch({ type: 'START_LISTENING' });
      return true;
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);
      resetVoiceUiState();
      if (/denied|restricted/.test(message)) {
        setMicPermissionDenied(true);
      } else {
        console.warn('[coach-stt] start failed', message);
        toast(t('coachMicError'));
      }
      return false;
    } finally {
      if (isInitial && startSeq === sttStartSeqRef.current) {
        sttStartingRef.current = false;
        setStartingMic(false);
      }
    }
  };

  const startSystemListening = async (): Promise<boolean> => {
    if (!scenario) return false;
    if (turnGate.active()) {
      cancelActiveTurn(false);
      setTurnError(null);
      dispatch({ type: 'RESET' });
    }
    await silenceTts();
    clearSegmentRestartTimer();
    fastSegmentEndsRef.current = 0;
    const startSeq = sttStartSeqRef.current + 1;
    sttStartSeqRef.current = startSeq;
    return launchSystemSegment(startSeq, true);
  };

  const abortVoiceInput = async (reason: 'user-cancel' | 'too-short' | 'silent') => {
    clearSegmentRestartTimer();
    sttStartSeqRef.current += 1;
    resetVoiceUiState();
    setInput(initialDraftBeforeVoiceRef.current);
    spokenPrefixRef.current = '';
    spokenInterimRef.current = '';
    if (sttConfig.provider !== 'system') {
      await stopCloudRecording('cancel');
    } else {
      sttRef.current?.abort();
      sttRef.current = null;
      dispatch({ type: 'RESET' });
    }
    if (reason === 'user-cancel') {
      hapticTick('warn', reduceMotion);
      toast(t('coachVoiceCancelled'));
    } else if (reason === 'too-short') {
      hapticTick('warn', reduceMotion);
      toast(t('coachHoldTooShort'));
    }
  };

  const lockVoiceInput = () => {
    isHoldingMicRef.current = false;
    voiceLockedRef.current = true;
    lockedDuringHoldRef.current = true;
    gestureZoneRef.current = 'none';
    setIsHoldingMic(false);
    setVoiceLocked(true);
    setGestureZone('none');
    hapticTick('light', reduceMotion);
  };

  const completeVoiceInput = async (outcome: 'send' | 'edit') => {
    clearSegmentRestartTimer();
    isHoldingMicRef.current = false;
    voiceLockedRef.current = false;
    gestureZoneRef.current = 'none';
    setIsHoldingMic(false);
    setVoiceLocked(false);
    setGestureZone('none');
    pendingReleaseRef.current = outcome;

    if (startingMic || sttStartingRef.current) {
      return;
    }
    if (sttConfig.provider !== 'system') {
      if (!cloudRecordingRef.current) {
        resetVoiceUiState();
        return;
      }
      await stopCloudRecording(outcome);
      return;
    }
    if (sttRef.current) {
      const activeStt = sttRef.current;
      sttRef.current = null;
      activeStt.stop();
      return;
    }
    const merged = joinTranscriptSegments(spokenPrefixRef.current, spokenInterimRef.current);
    resetVoiceUiState();
    dispatch({ type: 'STOP_LISTENING' });
    if (outcome === 'edit') {
      openKeyboardWithText(merged);
    } else if (merged.trim()) {
      void submit(merged);
    }
  };

  const readPendingRelease = (): PendingVoiceRelease => pendingReleaseRef.current;

  const startVoiceInput = async (startLocked = false) => {
    if (
      !scenario ||
      limitReached ||
      !!pendingRetryText ||
      startingMic ||
      sttStartingRef.current ||
      transcribing ||
      voiceLockedRef.current
    ) {
      return;
    }
    holdStartRef.current = Date.now();
    recordingStartedAtRef.current = Date.now();
    initialDraftBeforeVoiceRef.current = input.trim();
    spokenPrefixRef.current = initialDraftBeforeVoiceRef.current;
    spokenInterimRef.current = '';
    pendingReleaseRef.current = startLocked ? 'lock' : 'none';
    lockedDuringHoldRef.current = startLocked;
    gestureZoneRef.current = 'none';
    setGestureZone('none');
    if (startLocked) {
      isHoldingMicRef.current = false;
      voiceLockedRef.current = true;
      setIsHoldingMic(false);
      setVoiceLocked(true);
    } else {
      isHoldingMicRef.current = true;
      setIsHoldingMic(true);
    }

    const started =
      sttConfig.provider !== 'system'
        ? await startCloudRecording()
        : await startSystemListening();

    if (!started) {
      resetVoiceUiState();
      return;
    }

    const queued = readPendingRelease();
    if (queued === 'cancel') {
      await abortVoiceInput('user-cancel');
    } else if (queued === 'too-short') {
      await abortVoiceInput('too-short');
    } else if (queued === 'lock') {
      pendingReleaseRef.current = 'none';
      lockVoiceInput();
    } else if (queued === 'send' || queued === 'edit') {
      await completeVoiceInput(queued);
    }
  };

  useEffect(() => {
    if (!exitMode || finishedRef.current) return;
    finishedRef.current = true;
    const pendingId = pendingUserTurnIdRef.current;
    const inFlightText = pendingUserTurnTextRef.current;
    turnGate.cancel();
    clearSegmentRestartTimer();
    sttStartSeqRef.current += 1;
    sttStartingRef.current = false;
    resetVoiceUiState();
    void stopRecording();
    void silenceTts();
    sttRef.current?.abort();
    sttRef.current = null;
    const finalHistory = pendingId
      ? history.filter((turn) => turn.id !== pendingId)
      : history;
    void (async () => {
      if (exitMode === 'pause') {
        if (scenario) {
          const pausedPending = pendingRetryText.trim() || inFlightText.trim();
          await saveSessionDraft({
            scenarioId: scenario.id,
            scenarioTitle: scenario.title,
            source: scenario.source,
            interviewKind: effectiveInterviewKind,
            history: finalHistory,
            pendingText: pausedPending || undefined,
            turnIndex,
            mode,
            startedAt,
            savedAt: Date.now(),
          }).catch(() => undefined);
        }
        if (!mountedRef.current) return;
        if (router.canGoBack()) router.back();
        else router.replace('/(tabs)/rehearse');
        return;
      }
      // Wait for every queued save, then clear. Clearing first can lose a race
      // with an older save and resurrect an already-finished session.
      await clearSessionDraft().catch(() => undefined);
      if (!mountedRef.current) return;
      if (exitMode === 'discard') {
        router.replace('/(tabs)/rehearse');
        return;
      }
      router.replace({
        pathname: '/rehearse/summary',
        params: {
          scenarioId: scenario?.id ?? '',
          scenarioTitle: scenario?.title ?? '',
          history: JSON.stringify(wireHistory(finalHistory)),
          startedAt: String(startedAt),
          interviewKind: effectiveInterviewKind ?? '',
          profile: effectiveProfile ?? '',
        },
      });
    })();
  }, [
    clearSegmentRestartTimer,
    effectiveInterviewKind,
    effectiveProfile,
    exitMode,
    history,
    mode,
    pendingRetryText,
    resetVoiceUiState,
    router,
    scenario,
    silenceTts,
    startedAt,
    stopRecording,
    turnGate,
    turnIndex,
  ]);

  const finish = () => {
    setShowEnd(false);
    setExitMode('summary');
  };

  const pauseForLater = () => {
    setShowEnd(false);
    setExitMode('pause');
  };

  const discard = () => {
    setShowEnd(false);
    setExitMode('discard');
  };

  const requestExit = () => {
    if (!hasConversation) {
      clearSegmentRestartTimer();
      void silenceTts();
      sttStartSeqRef.current += 1;
      sttStartingRef.current = false;
      resetVoiceUiState();
      void stopRecording();
      sttRef.current?.abort();
      sttRef.current = null;
      setStartingMic(false);
      if (router.canGoBack()) router.back();
      else router.replace('/(tabs)/rehearse');
      return;
    }
    setShowEnd(true);
  };

  const micDisabled = limitReached || startingMic || transcribing || !!pendingRetryText;
  const micHandlersRef = useRef({
    disabled: micDisabled,
    reduceMotion,
    startVoiceInput,
    lockVoiceInput,
    abortVoiceInput,
    completeVoiceInput,
  });
  micHandlersRef.current = {
    disabled: micDisabled,
    reduceMotion,
    startVoiceInput,
    lockVoiceInput,
    abortVoiceInput,
    completeVoiceInput,
  };

  const micPanResponder = useMemo(
    () =>
      PanResponder.create({
        onStartShouldSetPanResponder: () => !micHandlersRef.current.disabled,
        onMoveShouldSetPanResponder: () => !micHandlersRef.current.disabled,
        onPanResponderTerminationRequest: () => false,
        onPanResponderGrant: () => {
          if (micHandlersRef.current.disabled) return;
          void micHandlersRef.current.startVoiceInput(false);
        },
        onPanResponderMove: (_event, gesture) => {
          if (!isHoldingMicRef.current || lockedDuringHoldRef.current) return;
          const heldMs = Date.now() - holdStartRef.current;
          if (shouldAutoLockHold(gesture.dx, gesture.dy, heldMs)) {
            if (sttStartingRef.current) {
              pendingReleaseRef.current = 'lock';
              lockedDuringHoldRef.current = true;
              isHoldingMicRef.current = false;
              voiceLockedRef.current = true;
              setIsHoldingMic(false);
              setVoiceLocked(true);
              setGestureZone('none');
            } else {
              micHandlersRef.current.lockVoiceInput();
            }
            return;
          }
          const nextZone = resolveHoldGestureZone(gesture.dx, gesture.dy);
          if (nextZone !== gestureZoneRef.current) {
            gestureZoneRef.current = nextZone;
            setGestureZone(nextZone);
            if (nextZone !== 'none') {
              hapticTick('light', micHandlersRef.current.reduceMotion);
            }
          }
        },
        onPanResponderRelease: () => {
          const heldMs = Date.now() - holdStartRef.current;
          const action = resolveHoldReleaseAction({
            heldMs,
            zone: gestureZoneRef.current,
            alreadyLocked: lockedDuringHoldRef.current,
          });
          if (action === 'noop') return;
          if (sttStartingRef.current) {
            pendingReleaseRef.current = action;
            isHoldingMicRef.current = false;
            setIsHoldingMic(false);
            setGestureZone('none');
            if (action === 'lock') {
              voiceLockedRef.current = true;
              setVoiceLocked(true);
            }
            return;
          }
          if (action === 'lock') {
            micHandlersRef.current.lockVoiceInput();
          } else if (action === 'cancel') {
            void micHandlersRef.current.abortVoiceInput('user-cancel');
          } else if (action === 'too-short') {
            void micHandlersRef.current.abortVoiceInput('too-short');
          } else if (action === 'send') {
            void micHandlersRef.current.completeVoiceInput('send');
          }
        },
        onPanResponderTerminate: () => {
          if (lockedDuringHoldRef.current || voiceLockedRef.current) return;
          if (sttStartingRef.current) {
            pendingReleaseRef.current = 'cancel';
            return;
          }
          void micHandlersRef.current.abortVoiceInput('silent');
        },
      }),
    []
  );

  if (!scenario) {
    return (
      <SafeAreaView style={[styles.container, { backgroundColor: c.studyBg }]} edges={['top', 'bottom']}>
        <View style={styles.topBar}>
          <BackButton onPress={() => router.back()} color={c.studyText} />
          <Text style={[styles.scenarioTitle, { color: c.studyText }]}>
            {t('coachLoadFailed')}
          </Text>
        </View>
        <Text style={{ color: c.studyMuted, textAlign: 'center', marginTop: 80 }}>
          {t('loadFailed')}
        </Text>
      </SafeAreaView>
    );
  }

  const avatarState =
    transcribing
      ? 'thinking'
      : session.state === 'listening' || voiceLocked
      ? 'listening'
      : session.state === 'thinking'
        ? 'thinking'
        : session.state === 'speaking' || isSpeakingTts
          ? 'speaking'
          : 'idle';
  const isInterview = !!effectiveInterviewKind;
  // 逐轮反馈只存在于非面试 + 反馈模式；它同时管住消息内联的那张卡。
  const showFeedback = !isInterview && mode === 'feedback';
  const liveText =
    input.trim() ||
    (session.state === 'listening' || voiceLocked
      ? t('coachListening')
      : session.pendingText && session.state === 'error'
        ? session.pendingText
        : '');
  const statusText =
    transcribing
      ? t('cloudTranscribing')
      : startingMic
        ? t('coachVoicePreparing')
        : session.state === 'listening' || voiceLocked
          ? t('coachListeningStatus')
          : session.state === 'thinking'
            ? t('coachThinkingStatus')
            : session.state === 'speaking' || isSpeakingTts
              ? t('coachSpeakingStatus')
              : t('coachWaitingStatus');

  const stopAudio = () => {
    const cancelled = cancelActiveTurn(true);
    if (cancelled) {
      setTurnError(null);
      setPendingRetryText('');
    }
    clearSegmentRestartTimer();
    void silenceTts();
    sttStartSeqRef.current += 1;
    sttStartingRef.current = false;
    resetVoiceUiState();
    void stopCloudRecording('cancel');
    sttRef.current?.abort();
    sttRef.current = null;
    setStartingMic(false);
    setTranscribing(false);
    setVolume(0);
    dispatch({ type: 'RESET' });
  };

  const openKeyboard = () => {
    clearSegmentRestartTimer();
    sttStartSeqRef.current += 1;
    sttStartingRef.current = false;
    resetVoiceUiState();
    void stopCloudRecording('cancel');
    sttRef.current?.abort();
    sttRef.current = null;
    setStartingMic(false);
    dispatch({ type: 'STOP_LISTENING' });
    if (pendingRetryText) {
      setInput(pendingRetryText);
      setPendingRetryText('');
    }
    setKeyboardOpen(true);
  };

  const closeKeyboard = () => {
    Keyboard.dismiss();
    setInputFocused(false);
    setKeyboardOpen(false);
  };

  const selectMode = (nextMode: 'feedback' | 'immersion') => {
    animateNextLayout(reduceMotion);
    setMode(nextMode);
    if (nextMode === 'immersion' && !immersionHintShownRef.current) {
      immersionHintShownRef.current = true;
      toast(t('coachImmersionSwitchHint'));
    }
  };

  const lastCoachLine = [...history].reverse().find((turn) => turn.role === 'coach')?.content ?? '';
  const trailingControl = resolveIdleTrailingControl({
    sessionState: session.state,
    transcribing,
    startingMic,
    isSpeakingTts,
  });
  const hasUnsentDraft = input.trim().length > 0 && !isRecordingActive;
  const canSendText =
    !!input.trim() && session.state !== 'thinking' && !limitReached && !pendingRetryText;
  const normalizedVolume = Math.max(0, Math.min(1, (volume + 2) / 12));
  const ringScale = reduceMotion || !isRecordingActive ? 1 : 1 + normalizedVolume * 0.14;
  const recordingStatusLabel = startingMic
    ? t('coachVoicePreparing')
    : gestureZone === 'cancel'
      ? t('coachReleaseToCancel')
      : gestureZone === 'lock'
        ? t('coachReleaseToLock')
        : voiceLocked
          ? t('coachVoiceLocked')
          : t('coachListeningStatus');

  if (micPermissionDenied) {
    return (
      <PermissionState
        onBack={requestExit}
        onSettings={() => void Linking.openSettings()}
        onKeyboard={() => {
          setMicPermissionDenied(false);
          openKeyboard();
        }}
      />
    );
  }

  return (
    <SafeAreaView style={[styles.container, { backgroundColor: c.studyBg }]} edges={['top', 'bottom']}>
      <KeyboardAvoidingView
        style={styles.container}
        behavior={Platform.OS === 'ios' ? 'padding' : undefined}
      >
        <View style={styles.topBar}>
          <Text
            numberOfLines={1}
            style={[styles.scenarioTitle, { color: c.studyText }]}
          >
            {scenario.title}
          </Text>
          <View style={styles.topPills}>
            <Text style={[styles.headPill, styles.tabularText, { backgroundColor: c.tagBg, color: c.inkLight }]}>
              {turnIndex} / {scenario.max_turns}
            </Text>
          </View>
          <MotionPressable
            testID="coach-end"
            accessibilityRole="button"
            accessibilityLabel={t('coachEnd')}
            onPress={requestExit}
            style={[styles.endChip, { borderColor: c.border }]}
          >
            <Text style={{ color: c.studyText, fontSize: 11.5, fontWeight: '800' }}>
              {t('coachEnd')}
            </Text>
          </MotionPressable>
        </View>

        <ScrollView
          ref={chatRef}
          contentContainerStyle={styles.content}
          keyboardShouldPersistTaps="handled"
          showsVerticalScrollIndicator={false}
          onContentSizeChange={() => {
            if (shouldScrollRef.current) {
              chatRef.current?.scrollToEnd({ animated: true });
              shouldScrollRef.current = false;
            }
          }}
          onScroll={(event) => {
            const { contentOffset, contentSize, layoutMeasurement } = event.nativeEvent;
            shouldScrollRef.current =
              contentOffset.y + layoutMeasurement.height >= contentSize.height - 36;
          }}
          scrollEventThrottle={16}
        >
          <View style={[styles.coachStrip, { backgroundColor: c.studyCard, borderColor: c.border }]}>
            <CoachAvatar
              state={avatarState}
              mood="friendly"
              size={44}
              volume={Math.max(0, Math.min(1, (volume + 2) / 12))}
              reduceMotion={reduceMotion}
            />
            <View style={styles.coachStripBody}>
              <Text style={[styles.coachName, { color: c.studyText }]}>
                {scenario.persona.name}
              </Text>
              <Text numberOfLines={1} style={[styles.coachRole, { color: c.studyMuted }]}>
                {scenario.persona.role} · {scenario.persona.accent ?? scenario.language}
              </Text>
            </View>
            <View style={styles.coachMeta}>
              <View style={styles.statusRow}>
                <View style={[styles.liveDot, { backgroundColor: c.accent }]} />
                <Text numberOfLines={1} style={{ color: cozy.accentDeep, fontSize: 9, fontWeight: '800' }}>
                  {statusText}
                </Text>
              </View>
              {quotaRemaining !== undefined && quotaRemaining !== null ? (
                <Text numberOfLines={1} style={[styles.tabularText, { color: c.studyMuted, fontSize: 9, fontWeight: '800' }]}>
                  {t('coachToday')} {quotaRemaining}
                </Text>
              ) : null}
            </View>
          </View>

          <View style={styles.messages}>
            <Messages
              history={history}
              showFeedback={showFeedback}
              showNextLines={!isInterview}
              personaInitial={scenario.persona.name.slice(0, 1).toUpperCase()}
              reduceMotion={reduceMotion}
              onSpeakText={play}
              onUseLine={handleUseSuggestedLine}
            />

            {liveText && (session.state === 'listening' || voiceLocked) ? (
              <View style={[styles.messageRow, styles.messageRowUser, styles.turnGap]}>
                <View
                  style={[
                    styles.messageBubble,
                    styles.userBubble,
                    { backgroundColor: cozy.accentSoft, borderColor: `${cozy.accent}2E` },
                  ]}
                >
                  <Text style={[styles.messageText, { color: c.studyText }]}>{liveText}</Text>
                  <Text style={{ color: c.studyMuted, fontSize: 10.5, marginTop: 4 }}>
                    {t('coachListening')}
                  </Text>
                </View>
              </View>
            ) : null}

            {session.state === 'thinking' || transcribing ? (
              <View style={[styles.messageRow, styles.messageRowCoach, styles.turnGap]}>
                <View style={[styles.messageAvatar, { backgroundColor: cozy.skySoft }]}>
                  <Text style={{ color: cozy.skyDeep, fontWeight: '900', fontSize: 11 }}>
                    {scenario.persona.name.slice(0, 1).toUpperCase()}
                  </Text>
              </View>
              <View style={[styles.typingBubble, { backgroundColor: c.studyCard, borderColor: c.border }]}>
                <Text style={{ color: c.studyMuted, fontSize: 13 }}>
                  {transcribing ? t('cloudTranscribing') : t('coachThinking')}
                </Text>
                <ThinkingDots color={c.accent} reduceMotion={reduceMotion} />
              </View>
              </View>
            ) : null}
          </View>

          {turnError ? (
            <View style={[styles.errorCard, { backgroundColor: cozy.accentSoft, borderLeftColor: c.accent }]}>
              <Text style={{ color: c.ink, fontWeight: '900', fontSize: 12.5 }}>
                {turnError.status === 429
                  ? t('coachQuotaReachedTitle')
                  : turnError.status === 400
                    ? t('coachRequestInvalidTitle')
                    : t('coachTurnFailedTitle')}
              </Text>
              <Text style={{ color: c.inkLight, lineHeight: 18, marginTop: 4, fontSize: 11.5 }}>
                {turnError.status === 429
                  ? t('coachQuotaReachedDesc')
                  : turnError.status === 400
                    ? t('coachRequestInvalidDesc')
                    : t('coachTurnFailedDesc')}
              </Text>
              {turnError.status !== 429 && turnError.status !== 400 ? (
                <MotionPressable
                  onPress={() => void submit(pendingRetryText || input)}
                  style={[styles.retryButton, { backgroundColor: c.card, borderColor: c.border, borderWidth: 1 }]}
                >
                  <Text style={{ color: cozy.accentDeep, fontWeight: '900', fontSize: 11.5 }}>{t('coachRetry')}</Text>
                </MotionPressable>
              ) : null}
            </View>
          ) : null}

          {pendingRetryText && !turnError ? (
            <View style={[styles.errorCard, { backgroundColor: c.tagBg, borderLeftColor: c.accent }]}>
              <Text style={{ color: c.ink, fontWeight: '900', fontSize: 12.5 }}>{t('coachInterruptedTitle')}</Text>
              <Text style={{ color: c.inkLight, lineHeight: 18, marginTop: 4, fontSize: 11.5 }}>
                {t('coachInterruptedDesc')}
              </Text>
              <View style={[styles.recoveryBubble, { backgroundColor: c.studyCard, borderColor: c.border }]}>
                <Text style={{ color: c.studyText, fontSize: 13, lineHeight: 19 }}>
                  {pendingRetryText}
                </Text>
              </View>
              <View style={styles.recoveryActions}>
                <MotionPressable
                  onPress={() => void submit(pendingRetryText)}
                  style={[styles.retryButton, { backgroundColor: c.card, borderColor: c.border, borderWidth: 1 }]}
                >
                  <Text style={{ color: cozy.accentDeep, fontWeight: '900', fontSize: 11.5 }}>{t('coachRetry')}</Text>
                </MotionPressable>
                <MotionPressable
                  onPress={() => {
                    setInput(pendingRetryText);
                    setPendingRetryText('');
                    setKeyboardOpen(true);
                  }}
                  style={styles.secondaryTextAction}
                >
                  <Text style={{ color: c.studyMuted, fontWeight: '600' }}>
                    {t('coachEditPending')}
                  </Text>
                </MotionPressable>
              </View>
            </View>
          ) : null}

          {limitReached ? (
            <View style={[styles.modeNote, { backgroundColor: c.tagBg }]}>
              <Text style={{ color: c.studyMuted, fontSize: 12, lineHeight: 18 }}>
                {t('coachTurnLimitReached')}
              </Text>
              <MotionPressable
                onPress={() => setShowEnd(true)}
                style={[styles.retryButton, { backgroundColor: c.card, borderColor: c.border, borderWidth: 1 }]}
              >
                <Text style={{ color: cozy.accentDeep, fontWeight: '900', fontSize: 11.5 }}>{t('coachFinishNow')}</Text>
              </MotionPressable>
            </View>
          ) : null}

          {isInterview ? (
            <View style={[styles.modeNote, { backgroundColor: c.tagBg }]}>
              <Text style={{ color: c.studyMuted, fontSize: 12, lineHeight: 18 }}>
                {t('coachInterviewModeHint')}
              </Text>
            </View>
          ) : null}

        </ScrollView>

        <View style={[styles.controls, { backgroundColor: c.studyBg }]}>
          {isRecordingActive ? (
            <View style={styles.dockTopRow}>
              <View
                style={[
                  styles.recordingBanner,
                  {
                    backgroundColor:
                      gestureZone === 'cancel' ? c.tagBg : c.accentLight,
                    borderColor:
                      gestureZone === 'cancel' ? c.border : c.accent,
                  },
                ]}
              >
                <View
                  style={[
                    styles.recordingDot,
                    { backgroundColor: gestureZone === 'cancel' ? c.studyMuted : c.accent },
                  ]}
                />
                <Text style={[styles.recordingTimer, styles.tabularText, { color: c.studyText }]}>
                  {formatRecordingDuration(recordingElapsedMs)}
                </Text>
                <Text style={[styles.recordingDivider, { color: c.studyMuted }]}>·</Text>
                {voiceLocked || gestureZone === 'lock' ? (
                  <CoachGlyph name="lock" color={c.accent} size={12} />
                ) : null}
                <Text
                  numberOfLines={1}
                  style={[
                    styles.recordingLabel,
                    { color: gestureZone === 'cancel' ? c.studyText : c.accent },
                  ]}
                >
                  {recordingStatusLabel}
                </Text>
              </View>
            </View>
          ) : !isInterview ? (
            <View style={styles.dockTopRow}>
              <View style={[styles.modeRail, { backgroundColor: c.tagBg }]}>
                <MotionPressable
                  accessibilityRole="button"
                  accessibilityState={{ selected: mode === 'feedback' }}
                  onPress={() => selectMode('feedback')}
                  style={[
                    styles.modeSegment,
                    mode === 'feedback' && [
                      styles.modeSegmentActive,
                      { backgroundColor: c.studyCard, borderColor: c.border },
                    ],
                  ]}
                >
                  <Text
                    style={{
                      color: mode === 'feedback' ? c.studyText : c.studyMuted,
                      fontSize: 11.5,
                      fontWeight: '800',
                    }}
                  >
                    {t('coachFeedbackMode')}
                  </Text>
                </MotionPressable>
                <MotionPressable
                  accessibilityRole="button"
                  accessibilityState={{ selected: mode === 'immersion' }}
                  onPress={() => selectMode('immersion')}
                  style={[
                    styles.modeSegment,
                    mode === 'immersion' && [
                      styles.modeSegmentActive,
                      { backgroundColor: c.studyCard, borderColor: c.border },
                    ],
                  ]}
                >
                  <Text
                    style={{
                      color: mode === 'immersion' ? c.studyText : c.studyMuted,
                      fontSize: 11.5,
                      fontWeight: '800',
                    }}
                  >
                    {t('coachImmersion')}
                  </Text>
                </MotionPressable>
              </View>
            </View>
          ) : null}

          {keyboardOpen ? (
            <>
              <View style={styles.composerRow}>
                <MotionPressable
                  testID="coach-switch-voice"
                  accessibilityRole="button"
                  accessibilityLabel={t('coachSwitchToVoice')}
                  onPress={closeKeyboard}
                  style={[
                    styles.roundControl,
                    { backgroundColor: c.studyCard, borderColor: c.border },
                  ]}
                >
                  <CoachGlyph name="mic" color={c.studyText} size={20} />
                </MotionPressable>

                <View
                  style={[
                    styles.composer,
                    {
                      backgroundColor: c.studyCard,
                      borderColor: inputFocused ? c.accent : c.border,
                    },
                  ]}
                >
                  <TextInput
                    ref={inputRef}
                    testID="coach-input"
                    accessibilityLabel="coach-input"
                    value={input}
                    onChangeText={setInput}
                    onFocus={() => setInputFocused(true)}
                    onBlur={() => setInputFocused(false)}
                    placeholder={t('coachInputPlaceholder')}
                    placeholderTextColor={c.studyMuted}
                    style={[styles.input, { color: c.studyText }]}
                    multiline
                    maxLength={2_000}
                    autoFocus
                  />
                  {input.length >= 1_600 ? (
                    <Text style={[styles.charCounter, styles.tabularText, { color: c.studyMuted }]}>
                      {input.length}/2000
                    </Text>
                  ) : null}
                  {session.state === 'thinking' ? (
                    <MotionPressable
                      testID="coach-stop"
                      accessibilityRole="button"
                      accessibilityLabel={t('coachStopAudio')}
                      hitSlop={8}
                      onPress={stopAudio}
                      style={[
                        styles.composerSend,
                        { backgroundColor: c.accentLight },
                      ]}
                    >
                      <CoachGlyph name="stop" color={c.accent} size={15} />
                    </MotionPressable>
                  ) : (
                    <MotionPressable
                      testID="coach-send"
                      accessibilityRole="button"
                      accessibilityLabel={t('coachSend')}
                      accessibilityState={{ disabled: !canSendText }}
                      disabled={!canSendText}
                      hitSlop={8}
                      onPress={() => void submit()}
                      style={[
                        styles.composerSend,
                        { backgroundColor: canSendText ? c.accent : c.tagBg },
                      ]}
                    >
                      <CoachGlyph
                        name="send"
                        color={canSendText ? c.buttonText : c.studyMuted}
                        size={17}
                      />
                    </MotionPressable>
                  )}
                </View>
              </View>
              <Text style={[styles.controlHint, { color: c.studyMuted }]}>
                {t('coachKeyboardHint')}
              </Text>
            </>
          ) : voiceLocked ? (
            <>
              <View style={styles.voiceRow}>
                <MotionPressable
                  testID="coach-voice-cancel"
                  accessibilityRole="button"
                  accessibilityLabel={t('coachCancelRecording')}
                  onPress={() => void abortVoiceInput('user-cancel')}
                  style={[
                    styles.roundControl,
                    { backgroundColor: c.studyCard, borderColor: c.border },
                  ]}
                >
                  <CoachGlyph name="close" color={c.studyText} size={19} />
                </MotionPressable>

                <View style={styles.micAnchor}>
                  <View
                    style={[
                      styles.micRing,
                      {
                        borderColor: c.accent,
                        backgroundColor: c.accentLight,
                        transform: [{ scale: ringScale }],
                      },
                    ]}
                  >
                    <MotionPressable
                      testID="coach-voice-send"
                      accessibilityRole="button"
                      accessibilityLabel={t('coachFinishAndSend')}
                      onPress={() => void completeVoiceInput('send')}
                      style={[
                        styles.mic,
                        { backgroundColor: c.accent },
                      ]}
                    >
                      <CoachGlyph name="send" color={c.buttonText} size={25} />
                    </MotionPressable>
                  </View>
                  <View
                    pointerEvents="none"
                    style={[
                      styles.lockBadge,
                      { backgroundColor: c.studyCard, borderColor: c.accent },
                    ]}
                  >
                    <CoachGlyph name="lock" color={c.accent} size={11} />
                  </View>
                </View>

                <MotionPressable
                  testID="coach-voice-edit"
                  accessibilityRole="button"
                  accessibilityLabel={t('coachEditTranscript')}
                  onPress={() => void completeVoiceInput('edit')}
                  style={[
                    styles.roundControl,
                    { backgroundColor: c.studyCard, borderColor: c.border },
                  ]}
                >
                  <CoachGlyph name="keyboard" color={c.studyText} size={19} />
                </MotionPressable>
              </View>
              <Text style={[styles.controlHint, { color: c.studyMuted }]}>
                {t('coachVoiceLockedHint')}
              </Text>
            </>
          ) : (
            <>
              <View style={styles.voiceRow}>
                {isHoldingMic ? (
                  <View
                    pointerEvents="none"
                    style={[
                      styles.roundControl,
                      {
                        backgroundColor:
                          gestureZone === 'cancel' ? c.accentLight : c.studyCard,
                        borderColor:
                          gestureZone === 'cancel' ? c.accent : c.border,
                      },
                    ]}
                  >
                    <CoachGlyph
                      name="close"
                      color={gestureZone === 'cancel' ? c.accent : c.studyMuted}
                      size={18}
                    />
                  </View>
                ) : (
                  <View style={styles.sideSlot}>
                    <MotionPressable
                      testID="coach-keyboard"
                      accessibilityLabel="coach-keyboard"
                      accessibilityRole="button"
                      onPress={openKeyboard}
                      style={[
                        styles.roundControl,
                        { backgroundColor: c.studyCard, borderColor: c.border },
                      ]}
                    >
                      <CoachGlyph name="keyboard" color={c.studyText} size={20} />
                    </MotionPressable>
                    {hasUnsentDraft ? (
                      <View
                        pointerEvents="none"
                        style={[
                          styles.draftDot,
                          { backgroundColor: c.accent, borderColor: c.studyBg },
                        ]}
                      />
                    ) : null}
                  </View>
                )}

                <View style={styles.micAnchor}>
                  {isHoldingMic ? (
                    <View
                      pointerEvents="none"
                      style={[
                        styles.slideLockPill,
                        {
                          backgroundColor:
                            gestureZone === 'lock' ? c.accentLight : c.studyCard,
                          borderColor:
                            gestureZone === 'lock' ? c.accent : c.border,
                        },
                      ]}
                    >
                      <CoachGlyph
                        name="lock"
                        color={gestureZone === 'lock' ? c.accent : c.studyMuted}
                        size={12}
                      />
                      <Text
                        style={{
                          color: gestureZone === 'lock' ? c.accent : c.studyMuted,
                          fontSize: 10.5,
                          fontWeight: '600',
                        }}
                      >
                        {t('coachSlideLock')}
                      </Text>
                    </View>
                  ) : null}

                  <View
                    style={[
                      styles.micRing,
                      {
                        borderColor: isRecordingActive ? c.accent : 'transparent',
                        backgroundColor: isRecordingActive ? c.accentLight : 'transparent',
                        transform: [{ scale: ringScale }],
                      },
                    ]}
                  >
                    <View
                      testID="coach-mic"
                      accessible
                      accessibilityLabel="coach-mic"
                      accessibilityRole="button"
                      accessibilityHint={t('coachVoiceControlHint')}
                      accessibilityState={{
                        disabled: micDisabled,
                        busy: startingMic || transcribing,
                      }}
                      accessibilityActions={[{ name: 'activate' }]}
                      onAccessibilityAction={() => {
                        if (!micDisabled) void startVoiceInput(true);
                      }}
                      {...micPanResponder.panHandlers}
                      style={[
                        styles.mic,
                        {
                          backgroundColor: micDisabled
                            ? c.tagBg
                            : c.accent,
                          opacity: startingMic || transcribing ? 0.65 : 1,
                        },
                      ]}
                    >
                      <CoachGlyph
                        name={
                          isHoldingMic && gestureZone === 'cancel'
                            ? 'close'
                            : isHoldingMic && gestureZone === 'lock'
                              ? 'lock'
                              : 'mic'
                        }
                        color={micDisabled ? c.studyMuted : cozy.brandFg}
                        size={24}
                      />
                    </View>
                  </View>
                </View>

                {isHoldingMic ? (
                  <View pointerEvents="none" style={styles.sideSlot} />
                ) : trailingControl === 'stop' ? (
                  <MotionPressable
                    testID="coach-stop"
                    accessibilityLabel="coach-stop"
                    accessibilityRole="button"
                    onPress={stopAudio}
                    style={[
                      styles.roundControl,
                      { backgroundColor: c.accentLight, borderColor: c.accent },
                    ]}
                  >
                    <CoachGlyph name="stop" color={c.accent} size={19} />
                  </MotionPressable>
                ) : (
                  <MotionPressable
                    testID="coach-replay"
                    accessibilityLabel={t('coachReplayLast')}
                    accessibilityRole="button"
                    accessibilityState={{ disabled: !lastCoachLine }}
                    disabled={!lastCoachLine}
                    onPress={() => void play(lastCoachLine)}
                    style={[
                      styles.roundControl,
                      { backgroundColor: c.studyCard, borderColor: c.border },
                    ]}
                  >
                    <CoachGlyph
                      name="speaker"
                      color={lastCoachLine ? c.studyText : c.studyMuted}
                      size={19}
                    />
                  </MotionPressable>
                )}
              </View>
              <Text style={[styles.controlHint, { color: c.studyMuted }]}>
                {isHoldingMic
                  ? gestureZone === 'cancel'
                    ? t('coachReleaseToCancel')
                    : gestureZone === 'lock'
                      ? t('coachReleaseToLock')
                      : t('coachReleaseToSend')
                  : isInterview
                    ? t('coachInterviewEndHint')
                    : sttConfig.provider !== 'system'
                      ? t('coachCloudVoiceControlHint')
                      : t('coachVoiceControlHint')}
              </Text>
            </>
          )}
        </View>
      </KeyboardAvoidingView>

      <EndSessionSheet
        visible={showEnd}
        onCancel={() => setShowEnd(false)}
        onConfirm={finish}
        onSaveDraft={hasConversation && !limitReached ? pauseForLater : undefined}
        onDiscard={hasConversation ? discard : undefined}
        cancelLabel={limitReached ? t('coachReviewSession') : undefined}
      />
    </SafeAreaView>
  );
}

function PermissionState({
  onBack,
  onSettings,
  onKeyboard,
}: {
  onBack: () => void;
  onSettings: () => void;
  onKeyboard: () => void;
}) {
  const { t } = useI18n();
  const { theme } = useTheme();
  const c = theme.colors;
  return (
    <SafeAreaView style={[styles.container, { backgroundColor: c.paper }]} edges={['top', 'bottom']}>
      <View style={styles.topBar}>
        <BackButton onPress={onBack} color={c.ink} />
        <Text style={[styles.scenarioTitle, { color: c.ink }]}>
          {t('coachPageTitle')}
        </Text>
      </View>
      <View style={styles.permissionBody}>
        <View style={[styles.permissionIcon, { backgroundColor: c.card, borderColor: c.border }]}>
          <CoachGlyph name="micOff" color={c.ink} size={30} />
        </View>
        <Text style={[styles.permissionTitle, { color: c.ink }]}>
          {t('coachPermissionMicTitle')}
        </Text>
        <Text style={[styles.permissionText, { color: c.inkMuted }]}>
          {t('coachPermissionMicDesc')}
        </Text>
        <Text style={[styles.permissionFoot, { color: c.inkMuted }]}>
          {t('coachPermissionMicFootnote')}
        </Text>
        <View style={styles.permissionActions}>
          <PrimaryButton label={t('coachOpenSettings')} onPress={onSettings} />
          <SecondaryButton label={t('coachUseKeyboard')} onPress={onKeyboard} />
        </View>
      </View>
    </SafeAreaView>
  );
}

const styles = StyleSheet.create({
  container: { flex: 1 },
  topBar: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 8,
    paddingHorizontal: 16,
    paddingTop: 4,
    paddingBottom: 8,
  },
  scenarioTitle: { flex: 1, minWidth: 0, fontSize: 16, fontWeight: '900' },
  topPills: { flexDirection: 'row', alignItems: 'center', gap: 6, flexShrink: 0 },
  headPill: { fontSize: 10, fontWeight: '800', borderRadius: 999, overflow: 'hidden', paddingHorizontal: 9, paddingVertical: 4 },
  endChip: { borderWidth: 1, borderRadius: 999, paddingHorizontal: 10, paddingVertical: 4, flexShrink: 0 },
  content: { paddingHorizontal: 13, paddingBottom: 16 },
  coachStrip: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 8,
    borderWidth: 1,
    borderRadius: 16,
    paddingHorizontal: 9,
    paddingVertical: 7,
  },
  coachStripBody: { flex: 1, minWidth: 0 },
  coachName: { fontSize: 12.5, fontWeight: '900' },
  coachRole: { fontSize: 9.5, fontWeight: '600', marginTop: 1 },
  coachMeta: { maxWidth: 96, alignItems: 'flex-end', gap: 2 },
  // 行间距由每一行自己的 marginTop 控制（同组贴紧 / 换组留白），所以这里不用 gap。
  messages: { marginTop: 12 },
  messageRow: { flexDirection: 'row', alignItems: 'flex-end', gap: 7 },
  messageRowTop: { alignItems: 'flex-start' },
  messageRowUser: { justifyContent: 'flex-end' },
  messageRowCoach: { justifyContent: 'flex-start' },
  sameRoleGap: { marginTop: 4 },
  turnGap: { marginTop: 12 },
  // 同一组里第二条起不画头像，但要缩进到与第一条气泡的左缘对齐（头像 28 + gap 7）。
  messageRowIndent: { paddingLeft: 35 },
  messageAvatar: {
    width: 28,
    height: 28,
    borderRadius: 14,
    alignItems: 'center',
    justifyContent: 'center',
    flexShrink: 0,
  },
  messageBubble: {
    maxWidth: '86%',
    borderRadius: 18,
    borderWidth: 1,
    paddingHorizontal: 11,
    paddingVertical: 9,
  },
  userBubble: { borderBottomRightRadius: 5 },
  coachBubble: { borderBottomLeftRadius: 5 },
  messageText: { fontSize: 13.5, lineHeight: 20, fontWeight: '600' },
  matchedSuggestion: {
    flexDirection: 'row',
    alignItems: 'flex-start',
    gap: 7,
    borderRadius: 10,
    padding: 8,
    marginTop: 8,
  },
  matchedSuggestionText: { flex: 1, minWidth: 0 },
  matchedSuggestionLabel: { fontSize: 10.5, fontWeight: '700', marginBottom: 3 },
  // 教练回复下方的中文翻译：比正文小一号、用弱化色，不抢英文原文。
  messageZh: { fontSize: 11, lineHeight: 16, marginTop: 4 },
  bubbleReplay: {
    alignSelf: 'flex-start',
    flexDirection: 'row',
    alignItems: 'center',
    gap: 4,
    borderWidth: 1,
    borderRadius: 999,
    paddingHorizontal: 8,
    paddingVertical: 4,
    marginTop: 8,
  },
  typingBubble: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 8,
    borderRadius: 16,
    borderBottomLeftRadius: 5,
    borderWidth: 1,
    paddingHorizontal: 12,
    paddingVertical: 10,
  },
  thinkingDots: { flexDirection: 'row', alignItems: 'center', gap: 4 },
  thinkingDot: { width: 5, height: 5, borderRadius: 3 },
  statusRow: { flexDirection: 'row', alignItems: 'center', gap: 6 },
  liveDot: { width: 6, height: 6, borderRadius: 3 },
  errorCard: { marginTop: 9, borderLeftWidth: 3, borderRadius: 14, paddingHorizontal: 11, paddingVertical: 10 },
  retryButton: { alignSelf: 'flex-start', borderRadius: 999, paddingHorizontal: 13, paddingVertical: 5, marginTop: 8 },
  recoveryBubble: { borderWidth: 1, borderRadius: 12, paddingHorizontal: 11, paddingVertical: 9, marginTop: 10 },
  recoveryActions: { flexDirection: 'row', alignItems: 'center', gap: 14, flexWrap: 'wrap' },
  secondaryTextAction: { alignSelf: 'flex-start', paddingVertical: 6, marginTop: 10 },
  modeNote: { marginTop: 10, borderRadius: 12, padding: 11 },
  controls: {
    paddingHorizontal: 16,
    paddingTop: 6,
    paddingBottom: 10,
  },
  dockTopRow: {
    minHeight: 32,
    alignItems: 'center',
    justifyContent: 'center',
    marginBottom: 10,
  },
  modeRail: {
    flexDirection: 'row',
    borderRadius: 999,
    padding: 3,
    gap: 2,
  },
  modeSegment: {
    borderRadius: 999,
    paddingHorizontal: 13,
    paddingVertical: 5,
    borderWidth: StyleSheet.hairlineWidth,
    borderColor: 'transparent',
  },
  modeSegmentActive: {
    borderWidth: StyleSheet.hairlineWidth,
  },
  recordingBanner: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 6,
    borderWidth: StyleSheet.hairlineWidth,
    borderRadius: 999,
    paddingHorizontal: 12,
    paddingVertical: 5,
    maxWidth: '92%',
  },
  recordingDot: {
    width: 7,
    height: 7,
    borderRadius: 4,
  },
  recordingTimer: {
    fontSize: 12,
    fontWeight: '700',
  },
  recordingDivider: {
    fontSize: 11,
  },
  recordingLabel: {
    fontSize: 11.5,
    fontWeight: '600',
    flexShrink: 1,
  },
  voiceRow: {
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'center',
    gap: 24,
  },
  sideSlot: {
    width: 42,
    height: 42,
    alignItems: 'center',
    justifyContent: 'center',
  },
  roundControl: {
    width: 42,
    height: 42,
    borderRadius: 21,
    borderWidth: 1,
    alignItems: 'center',
    justifyContent: 'center',
  },
  draftDot: {
    position: 'absolute',
    top: 1,
    right: 1,
    width: 10,
    height: 10,
    borderRadius: 5,
    borderWidth: 2,
  },
  micAnchor: {
    width: 68,
    height: 68,
    alignItems: 'center',
    justifyContent: 'center',
  },
  slideLockPill: {
    position: 'absolute',
    bottom: 84,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 4,
    borderWidth: 1,
    borderRadius: 999,
    paddingHorizontal: 11,
    paddingVertical: 5,
    zIndex: 5,
  },
  lockBadge: {
    position: 'absolute',
    top: 2,
    right: 2,
    width: 22,
    height: 22,
    borderRadius: 11,
    borderWidth: 1,
    alignItems: 'center',
    justifyContent: 'center',
  },
  micRing: {
    width: 68,
    height: 68,
    borderRadius: 34,
    borderWidth: 2,
    alignItems: 'center',
    justifyContent: 'center',
  },
  mic: {
    width: 58,
    height: 58,
    borderRadius: 29,
    alignItems: 'center',
    justifyContent: 'center',
  },
  composerRow: {
    flexDirection: 'row',
    alignItems: 'flex-end',
    gap: 10,
  },
  composer: {
    flex: 1,
    minHeight: 46,
    maxHeight: 116,
    borderWidth: 1,
    borderRadius: 22,
    paddingLeft: 14,
    paddingRight: 7,
    paddingVertical: 6,
    flexDirection: 'row',
    alignItems: 'flex-end',
    gap: 8,
  },
  input: {
    flex: 1,
    fontSize: 15,
    lineHeight: 21,
    minHeight: 32,
    maxHeight: 96,
    paddingTop: Platform.OS === 'ios' ? 6 : 4,
    paddingBottom: Platform.OS === 'ios' ? 6 : 4,
  },
  charCounter: {
    fontSize: 10.5,
    paddingBottom: 9,
  },
  composerSend: {
    width: 34,
    height: 34,
    borderRadius: 17,
    alignItems: 'center',
    justifyContent: 'center',
    flexShrink: 0,
  },
  controlHint: { textAlign: 'center', fontSize: 10.5, fontWeight: '600', marginTop: 8 },
  tabularText: { fontVariant: ['tabular-nums'] },
  permissionBody: { flex: 1, alignItems: 'center', justifyContent: 'center', paddingHorizontal: 34, paddingBottom: 70 },
  permissionIcon: { width: 76, height: 76, borderRadius: 22, borderWidth: 1, alignItems: 'center', justifyContent: 'center' },
  permissionTitle: { fontSize: 17, fontWeight: '900', marginTop: 16, textAlign: 'center' },
  permissionText: { fontSize: 11.5, lineHeight: 18, marginTop: 8, textAlign: 'center' },
  permissionFoot: { fontSize: 10, lineHeight: 16, marginTop: 8, textAlign: 'center' },
  permissionActions: { alignSelf: 'stretch', gap: 8, marginTop: 20 },
});
