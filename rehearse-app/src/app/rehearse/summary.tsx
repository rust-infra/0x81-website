import { useLocalSearchParams, useRouter } from 'expo-router';
import { useEffect, useRef, useState } from 'react';
import { ActivityIndicator, ScrollView, StyleSheet, Text, View } from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import { MotionPressable } from '../../components/MotionPressable';
import { Reveal } from '../../components/Reveal';
import {
  CoachGlyph,
  CoachHeader,
  PrimaryButton,
  SecondaryButton,
} from '../../components/rehearse/CoachUi';
import { ENGLISH_SCENARIOS } from '../../lib/english-learning-data';
import { listCoachScenarios, postCoachSummary } from '../../lib/rehearse-api-runtime';
import { deterministicHistoryId, summaryRecordFromSession } from '../../lib/rehearse-history';
import { buildInterviewProfilePayload } from '../../lib/rehearse-session';
import {
  deleteRehearseHistory,
  loadCustomScenarios,
  loadInterviewProfiles,
  saveRehearseHistory,
} from '../../lib/rehearse-storage';
import type {
  CoachHistoryRecord,
  CoachScenario,
  CoachSummaryResponse,
  CoachTurn,
  MaterialContext,
  MaterialKind,
} from '../../lib/rehearse-types';
import { useI18n } from '../../lib/i18n';
import { animateNextLayout, useReducedMotion } from '../../lib/motion';
import { getSpeechSettings, speak } from '../../lib/speech';
import { useTheme } from '../../lib/theme-context';
import { useToast } from '../../lib/toast';
import { cardStyle } from '../../lib/ui';

function fallbackScenario(scenarioId: string, scenarioTitle?: string): CoachScenario {
  const isPreset =
    !scenarioId.startsWith('custom_') && !scenarioId.startsWith('english_');
  return {
    id: scenarioId,
    source: isPreset ? 'preset' : 'custom',
    category: scenarioId.startsWith('interview_') ? 'interview' : 'daily',
    language: 'en-US',
    title: scenarioTitle?.trim() || scenarioId.replace(/_/g, ' '),
    description: '',
    persona: { name: 'Coach', role: 'Coach', accent: null, tone: 'friendly' },
    setting: 'meeting',
    opening_line: '',
    focus_points: [],
    difficulty: 'core',
    max_turns: 10,
  };
}

export default function CoachSummaryScreen() {
  const params = useLocalSearchParams<{
    record?: string;
    scenarioId?: string;
    scenarioTitle?: string;
    history?: string;
    startedAt?: string;
    interviewKind?: string;
    profile?: string;
  }>();
  const router = useRouter();
  const { t, lang } = useI18n();
  const { theme } = useTheme();
  const toast = useToast();
  const reduceMotion = useReducedMotion();
  const c = theme.colors;
  const sessionStartedAtRef = useRef(() => Number(params.startedAt) || Date.now());
  const startedAtValue = Number(params.startedAt) || sessionStartedAtRef.current();
  const [summary, setSummary] = useState<CoachSummaryResponse | null>(null);
  const [scenario, setScenario] = useState<CoachScenario | null>(null);
  const [loading, setLoading] = useState(true);
  const [failed, setFailed] = useState(false);
  const [errorReason, setErrorReason] = useState<'network' | 'invalid' | null>(null);
  const [saved, setSaved] = useState(false);
  const [recordId, setRecordId] = useState<string | null>(null);
  const [retryCount, setRetryCount] = useState(0);
  const [hydratedProfile, setHydratedProfile] = useState<string | undefined>(
    params.profile || undefined
  );
  // 时长在进入复盘页那一刻冻结：网络失败后隔半分钟点重试，不应把等待时间算进练习时长。
  const [durationSeconds, setDurationSeconds] = useState(() =>
    Math.max(1, Math.round((Date.now() - startedAtValue) / 1000))
  );
  // 本局自动落盘只做一次：用户若主动点「从历史移除」，切语言重渲染时不该静默塞回去。
  const autoSavedRef = useRef(false);
  // 已经成功生成过 summary 后，仅因切换语言刷新场景标题时不重打 LLM 总结接口。
  const generatedSummaryRef = useRef<CoachSummaryResponse | null>(null);

  useEffect(() => {
    let cancelled = false;
    void (async () => {
      if (params.record) {
        try {
          const record = JSON.parse(params.record) as CoachHistoryRecord;
          const [presets, custom] = await Promise.all([
            listCoachScenarios(lang).catch(() => []),
            loadCustomScenarios(),
          ]);
          if (cancelled) return;
          const localized = [...presets, ...custom, ...ENGLISH_SCENARIOS].find(
            (item) => item.id === record.scenarioId
          );
          setSummary(record.summary);
          setDurationSeconds(record.durationSeconds);
          setScenario(localized ?? fallbackScenario(record.scenarioId, record.scenarioTitle));
          autoSavedRef.current = true;
          animateNextLayout(reduceMotion);
          setRecordId(record.id);
          setSaved(true);
          setFailed(false);
          setErrorReason(null);
          setLoading(false);
          return;
        } catch {
          // fall through to API summary
        }
      }

      const [presets, custom, profiles] = await Promise.all([
        listCoachScenarios(lang).catch(() => []),
        loadCustomScenarios(),
        params.interviewKind && !params.profile
          ? loadInterviewProfiles().catch(() => [])
          : Promise.resolve([]),
      ]);
      if (cancelled) return;

      const allScenarios = [...presets, ...custom, ...ENGLISH_SCENARIOS];
      const matched = allScenarios.find((item) => item.id === params.scenarioId) ?? null;
      const current =
        matched ??
        (params.scenarioId ? fallbackScenario(params.scenarioId, params.scenarioTitle) : null);
      setScenario(current);

      if (generatedSummaryRef.current && retryCount === 0) {
        setLoading(false);
        return;
      }

      const history = parseHistory(params.history);
      if (!current || history.length === 0) {
        setFailed(true);
        setErrorReason('invalid');
        setLoading(false);
        return;
      }

      setLoading(true);
      setFailed(false);
      setErrorReason(null);

      const resolvedProfile =
        params.profile || buildInterviewProfilePayload(profiles, params.interviewKind);
      if (resolvedProfile) setHydratedProfile(resolvedProfile);

      let material: MaterialContext | undefined;
      if (params.interviewKind && resolvedProfile) {
        material = {
          kind: (params.interviewKind === 'job' || params.interviewKind === 'resume_job'
            ? params.interviewKind
            : 'resume') as MaterialKind | 'resume_job',
          profile: resolvedProfile,
        };
      }

      try {
        const result = await postCoachSummary({
          scenario: current,
          scenario_id: current.source === 'preset' ? current.id : undefined,
          history,
          language: current.language,
          material,
        });
        if (cancelled) return;
        generatedSummaryRef.current = result;
        setSummary(result);

        if (!autoSavedRef.current) {
          autoSavedRef.current = true;
          const id = deterministicHistoryId(current.id, startedAtValue);
          const record = summaryRecordFromSession(
            {
              scenarioId: current.id,
              scenarioTitle: current.title || params.scenarioTitle || current.id,
              durationSeconds: Math.max(1, durationSeconds),
              startedAt: startedAtValue,
            },
            result,
            id
          );
          try {
            await saveRehearseHistory(record);
            if (!cancelled) {
              animateNextLayout(reduceMotion);
              setRecordId(id);
              setSaved(true);
            }
          } catch {
            // 存储异常时不阻断复盘展示，用户仍可手动点保存。
          }
        }
      } catch {
        if (!cancelled) {
          setFailed(true);
          setErrorReason('network');
        }
      } finally {
        if (!cancelled) setLoading(false);
      }
    })();

    return () => {
      cancelled = true;
    };
  }, [
    durationSeconds,
    lang,
    params.history,
    params.interviewKind,
    params.profile,
    params.record,
    params.scenarioId,
    params.scenarioTitle,
    retryCount,
    startedAtValue,
  ]);

  const play = async (text: string) => {
    const settings = await getSpeechSettings();
    await speak(text, {
      language: scenario?.language ?? 'en-US',
      voiceId:
        scenario?.language === 'zh-CN'
          ? settings.speech_zh_voice
          : settings.speech_voice,
    });
  };

  const toggleHistorySave = async () => {
    if (!summary) return;
    if (saved && recordId) {
      await deleteRehearseHistory(recordId);
      animateNextLayout(reduceMotion);
      setSaved(false);
      toast(t('coachHistoryRemoved'));
      return;
    }
    const targetScenarioId = scenario?.id ?? params.scenarioId ?? 'unknown';
    const id = recordId ?? deterministicHistoryId(targetScenarioId, startedAtValue);
    const record = summaryRecordFromSession(
      {
        scenarioId: targetScenarioId,
        scenarioTitle: scenario?.title ?? params.scenarioTitle ?? targetScenarioId,
        durationSeconds: Math.max(1, durationSeconds),
        startedAt: startedAtValue,
      },
      summary,
      id
    );
    await saveRehearseHistory(record);
    animateNextLayout(reduceMotion);
    setRecordId(id);
    setSaved(true);
    toast(t('coachHistorySavedToast'));
  };

  const retrySummary = () => {
    generatedSummaryRef.current = null;
    setFailed(false);
    setErrorReason(null);
    setLoading(true);
    setRetryCount((count) => count + 1);
  };

  const restartSession = () => {
    router.replace({
      pathname: '/rehearse/session',
      params: {
        scenarioId: scenario?.id ?? params.scenarioId ?? '',
        source: scenario?.source ?? 'preset',
        interviewKind: params.interviewKind,
        profile: hydratedProfile,
      },
    });
  };

  const isInterview = !!summary?.interview_feedback || !!params.interviewKind;
  const sceneLabel = (scenario?.id ?? params.scenarioId ?? 'rehearse')
    .replace(/_/g, ' ')
    .toUpperCase();
  const duration = `${Math.floor(durationSeconds / 60)}:${String(durationSeconds % 60).padStart(2, '0')}`;

  return (
    <SafeAreaView style={[styles.container, { backgroundColor: c.paper }]} edges={['top', 'bottom']}>
      <CoachHeader
        title={isInterview ? t('coachInterviewDebrief') : t('coachSessionSummary')}
        onBack={() => {
          if (router.canGoBack()) router.back();
          else router.replace('/(tabs)/rehearse');
        }}
        right={
          saved && !loading && !failed ? (
            <View style={[styles.savedBadge, { backgroundColor: c.accentLight }]}>
              <CoachGlyph name="check" color={c.accent} size={12} />
              <Text style={[styles.savedBadgeText, { color: c.accent }]}>
                {t('coachAutoSavedBadge')}
              </Text>
            </View>
          ) : null
        }
      />

      {loading ? (
        <View style={styles.center}>
          <ActivityIndicator color={c.accent} />
          <Text style={{ color: c.inkMuted, marginTop: 12 }}>{t('coachSummaryLoading')}</Text>
        </View>
      ) : failed || !summary ? (
        <Reveal style={styles.errorState}>
          <View style={[styles.errorIcon, { backgroundColor: c.card, borderColor: c.border }]}>
            <CoachGlyph name="alert" color={c.accent} size={28} />
          </View>
          {scenario?.title ? (
            <Text numberOfLines={1} style={[styles.errorScenario, { color: c.inkMuted }]}>
              {scenario.title}
            </Text>
          ) : null}
          <Text style={[styles.errorTitle, { color: c.ink }]}>
            {t('coachSummaryFailedTitle')}
          </Text>
          <Text style={[styles.errorDesc, { color: c.inkMuted }]}>
            {errorReason === 'invalid'
              ? t('coachSummaryInvalidDesc')
              : t('coachSummaryFailedDesc')}
          </Text>
          <View style={styles.errorActions}>
            {errorReason !== 'invalid' ? (
              <PrimaryButton
                label={t('coachSummaryRetry')}
                onPress={retrySummary}
                variant="accent"
              />
            ) : null}
            {scenario?.id ? (
              <SecondaryButton label={t('coachTryAgain')} onPress={restartSession} />
            ) : null}
            <SecondaryButton
              label={t('coachBackToHome')}
              onPress={() => router.replace('/(tabs)/rehearse')}
            />
          </View>
        </Reveal>
      ) : (
        <ScrollView contentContainerStyle={styles.body} showsVerticalScrollIndicator={false}>
          <Reveal>
          <View style={[cardStyle(c.card, c.border), styles.hero]}>
            <Text style={[styles.scene, { color: c.inkMuted }]}>{sceneLabel}</Text>
            <Text style={[styles.heroTitle, { color: c.ink }]}>{scenario?.title}</Text>
            <View style={[styles.stats, { borderTopColor: c.divider }]}>
              <Stat value={String(summary.stats.turns)} label={t('coachRounds')} />
              <Stat value={String(summary.stats.corrections)} label={t('coachCorrections')} />
              <Stat value={duration} label={t('coachDuration')} />
            </View>
          </View>
          </Reveal>

          <SummaryPanel title={t('coachOverall')} delay={50}>
            <Text selectable style={[styles.bodyText, { color: c.ink }]}>{summary.overall_zh}</Text>
            <Text selectable style={[styles.bodyText, styles.en, { color: c.inkMuted }]}>
              {summary.overall_en}
            </Text>
          </SummaryPanel>

          {summary.strengths.length ? (
            <SummaryPanel title={t('coachHighlights')} delay={100}>
              {summary.strengths.map((item) => (
                <View key={item} style={styles.listItem}>
                  <View style={styles.markerWrap}>
                    <CoachGlyph name="check" color={c.accent} size={14} />
                  </View>
                  <Text selectable style={[styles.itemText, { color: c.ink }]}>{item}</Text>
                </View>
              ))}
            </SummaryPanel>
          ) : null}

          {summary.improvements.length ? (
            <SummaryPanel title={t('coachImprovements')} delay={140}>
              {summary.improvements.map((item) => (
                <View key={item} style={styles.listItem}>
                  <View style={styles.markerWrap}>
                    <CoachGlyph name="arrowRight" color={c.accent} size={14} />
                  </View>
                  <Text selectable style={[styles.itemText, { color: c.ink }]}>{item}</Text>
                </View>
              ))}
            </SummaryPanel>
          ) : null}

          {summary.interview_feedback ? (
            <SummaryPanel title={t('coachInterviewFeedback')} delay={180}>
              <Text selectable style={[styles.itemText, { color: c.ink }]}>
                {summary.interview_feedback.star_structure}
              </Text>
              <Text selectable style={[styles.itemText, { color: c.ink, marginTop: 8 }]}>
                {summary.interview_feedback.quantified_impact}
              </Text>
              {summary.interview_feedback.weak_spots.map((item) => (
                <View key={item} style={styles.listItem}>
                  <View style={styles.markerWrap}>
                    <CoachGlyph name="arrowRight" color={c.accent} size={14} />
                  </View>
                  <Text selectable style={[styles.itemText, { color: c.ink }]}>{item}</Text>
                </View>
              ))}
            </SummaryPanel>
          ) : null}

          {summary.expressions.length ? (
            <SummaryPanel
              title={isInterview ? t('coachPhrasesToAdd') : t('coachExpressions')}
              delay={220}
            >
              {summary.expressions.map((expression) => (
                <View
                  key={expression.text}
                  style={[styles.phrase, { backgroundColor: c.inputBg, borderColor: c.border }]}
                >
                  <View style={{ flex: 1 }}>
                    <Text selectable style={{ color: c.ink, fontSize: 13, fontWeight: '500' }}>
                      {expression.text}
                    </Text>
                    <Text selectable style={{ color: c.inkMuted, fontSize: 11.5, marginTop: 2 }}>
                      {expression.translation}
                    </Text>
                  </View>
                  <MotionPressable
                    accessibilityRole="button"
                    accessibilityLabel={`${t('coachReplay')}: ${expression.text}`}
                    hitSlop={8}
                    onPress={() => void play(expression.text)}
                    style={styles.phraseReplay}
                  >
                    <CoachGlyph name="speaker" color={c.inkLight} size={15} />
                    <Text style={{ color: c.inkLight, fontSize: 11 }}>{t('coachReplay')}</Text>
                  </MotionPressable>
                </View>
              ))}
            </SummaryPanel>
          ) : null}

          <Reveal delay={260}>
          <View style={styles.actions}>
            <PrimaryButton label={t('coachTryAgain')} onPress={restartSession} />
            <SecondaryButton
              label={t('coachChangeScenario')}
              onPress={() => router.replace('/(tabs)/rehearse')}
            />
            <MotionPressable
              accessibilityRole="button"
              hitSlop={8}
              onPress={() => void toggleHistorySave()}
              style={styles.saveLink}
            >
              <Text style={{ color: saved ? c.inkMuted : c.accent, fontWeight: '600', fontSize: 13 }}>
                {saved ? t('coachRemoveHistory') : t('coachSaveHistory')}
              </Text>
            </MotionPressable>
          </View>
          </Reveal>
        </ScrollView>
      )}
    </SafeAreaView>
  );
}

function SummaryPanel({
  title,
  children,
  delay = 0,
}: {
  title: string;
  children: React.ReactNode;
  delay?: number;
}) {
  const { theme } = useTheme();
  const c = theme.colors;
  return (
    <Reveal delay={delay}>
    <View style={[cardStyle(c.card, c.border), styles.panel]}>
      <Text style={[styles.panelTitle, { color: c.inkMuted }]}>{title}</Text>
      {children}
    </View>
    </Reveal>
  );
}

function Stat({ value, label }: { value: string; label: string }) {
  const { theme } = useTheme();
  const c = theme.colors;
  return (
    <View style={styles.stat}>
      <Text style={[styles.statValue, { color: c.ink }]}>{value}</Text>
      <Text style={[styles.statLabel, { color: c.inkMuted }]} numberOfLines={1}>
        {label}
      </Text>
    </View>
  );
}

function parseHistory(raw?: string): CoachTurn[] {
  if (!raw) return [];
  try {
    const parsed = JSON.parse(raw) as CoachTurn[];
    return Array.isArray(parsed) ? parsed : [];
  } catch {
    return [];
  }
}

const styles = StyleSheet.create({
  container: { flex: 1 },
  center: { flex: 1, alignItems: 'center', justifyContent: 'center', padding: 30 },
  savedBadge: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 4,
    borderRadius: 999,
    paddingHorizontal: 9,
    paddingVertical: 4,
  },
  savedBadgeText: { fontSize: 11, fontWeight: '600' },
  errorState: {
    flex: 1,
    alignItems: 'center',
    justifyContent: 'center',
    paddingHorizontal: 32,
    paddingBottom: 56,
  },
  errorIcon: {
    width: 76,
    height: 76,
    borderRadius: 22,
    borderWidth: 1,
    alignItems: 'center',
    justifyContent: 'center',
  },
  errorScenario: { fontSize: 12, fontWeight: '600', marginTop: 18 },
  errorTitle: { fontSize: 19, fontWeight: '700', marginTop: 6, textAlign: 'center' },
  errorDesc: { fontSize: 13, lineHeight: 20, marginTop: 9, textAlign: 'center' },
  errorActions: { alignSelf: 'stretch', gap: 10, marginTop: 24 },
  body: { paddingHorizontal: 20, paddingBottom: 40 },
  hero: { alignItems: 'center', padding: 18 },
  scene: { fontSize: 11, letterSpacing: 1.3, textAlign: 'center' },
  heroTitle: { fontSize: 19, fontWeight: '700', marginTop: 7, textAlign: 'center' },
  stats: { flexDirection: 'row', alignSelf: 'stretch', borderTopWidth: 1, marginTop: 16, paddingTop: 14 },
  stat: { flex: 1, alignItems: 'center' },
  statValue: { fontSize: 19, fontWeight: '700', fontVariant: ['tabular-nums'] },
  statLabel: { fontSize: 10.5, marginTop: 3 },
  panel: { marginTop: 12, padding: 15 },
  panelTitle: { fontSize: 12, fontWeight: '700', letterSpacing: 0.5, marginBottom: 10 },
  bodyText: { fontSize: 13, lineHeight: 21 },
  en: { marginTop: 7 },
  listItem: { flexDirection: 'row', alignItems: 'flex-start', gap: 8, marginTop: 8 },
  markerWrap: { width: 16, paddingTop: 3, alignItems: 'center' },
  itemText: { flex: 1, fontSize: 13, lineHeight: 20 },
  phrase: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 10,
    borderRadius: 12,
    borderWidth: 1,
    padding: 11,
    marginTop: 8,
  },
  phraseReplay: { flexDirection: 'row', alignItems: 'center', gap: 4, minHeight: 32 },
  actions: { gap: 10, marginTop: 18 },
  saveLink: { alignItems: 'center', paddingVertical: 10, minHeight: 44, justifyContent: 'center' },
});
