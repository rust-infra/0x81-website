import { useFocusEffect, useRouter } from 'expo-router';
import {
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
  type ReactNode,
} from 'react';
import {
  ActivityIndicator,
  Animated,
  Easing,
  ScrollView,
  StyleSheet,
  Text,
  View,
} from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import { MotionPressable } from '../../components/MotionPressable';
import { Reveal } from '../../components/Reveal';
import {
  CoachGlyph,
  CoachGroup,
  CoachRow,
  CoachRowAction,
  type CoachGlyphName,
} from '../../components/rehearse/CoachUi';
import { UnavailableState } from '../../components/rehearse/UnavailableState';
import { ENGLISH_SCENARIOS } from '../../lib/english-learning-data';
import { getCoachQuota, listCoachScenarios } from '../../lib/rehearse-api-runtime';
import { resolveScenarioTitle } from '../../lib/rehearse-history';
import {
  canStartCoach,
  groupScenarios,
  quotaLabel,
  shouldShowCoachInitialLoading,
} from '../../lib/rehearse-selection';
import { activeSessionDraft } from '../../lib/rehearse-session';
import {
  clearSessionDraft,
  deleteCustomScenario,
  loadCustomScenarios,
  loadRehearseHistory,
  loadSessionDraft,
  saveCustomScenario,
} from '../../lib/rehearse-storage';
import type {
  CoachHistoryRecord,
  CoachQuotaStatus,
  CoachScenario,
  CoachSessionDraft,
} from '../../lib/rehearse-types';
import { useI18n } from '../../lib/i18n';
import { animateNextLayout, useReducedMotion } from '../../lib/motion';
import { useTheme } from '../../lib/theme-context';
import { confirmAsync, useToast } from '../../lib/toast';
import { serif } from '../../lib/ui';

const CATEGORY_LABEL = {
  interview: 'coachCategoryInterview',
  pitch: 'coachCategoryPitch',
  hard_talk: 'coachCategoryHardTalk',
  daily: 'coachCategoryDaily',
} as const;

const SCENARIO_ORDER: Record<string, number> = {
  remote_small_talk: 0,
  ask_for_help: 1,
  one_on_one: 2,
  standup_update: 0,
  code_review: 1,
  design_discussion: 2,
  incident_sync: 0,
  scope_deadline: 1,
};

const SCENARIO_ICONS: Record<string, CoachGlyphName> = {
  ask_for_help: 'person',
  one_on_one: 'manager',
  remote_small_talk: 'chat',
  standup_update: 'standup',
  code_review: 'review',
  design_discussion: 'design',
  incident_sync: 'alert',
  scope_deadline: 'deadline',
  interview_screening: 'person',
  interview_behavioral: 'person',
  interview_technical: 'person',
};

export default function CoachScreen() {
  const router = useRouter();
  const { t, lang } = useI18n();
  const { theme } = useTheme();
  const toast = useToast();
  const reduceMotion = useReducedMotion();
  const c = theme.colors;
  const [quota, setQuota] = useState<CoachQuotaStatus | null>(null);
  const [presets, setPresets] = useState<CoachScenario[]>([]);
  const [customScenarios, setCustomScenarios] = useState<CoachScenario[]>([]);
  const [history, setHistory] = useState<CoachHistoryRecord[]>([]);
  const [draft, setDraft] = useState<CoachSessionDraft | null>(null);
  const [loading, setLoading] = useState(true);
  const [loadError, setLoadError] = useState(false);
  const hasLoadedRef = useRef(false);
  const loadRequestRef = useRef(0);

  const load = useCallback(async () => {
    const requestId = ++loadRequestRef.current;
    if (shouldShowCoachInitialLoading(hasLoadedRef.current)) setLoading(true);
    const [quotaResult, scenarioResult, customResult, historyResult, draftResult] =
      await Promise.allSettled([
        getCoachQuota(),
        listCoachScenarios(lang),
        loadCustomScenarios(),
        loadRehearseHistory(),
        loadSessionDraft(),
      ]);
    if (requestId !== loadRequestRef.current) return;

    if (quotaResult.status === 'fulfilled') setQuota(quotaResult.value);
    if (scenarioResult.status === 'fulfilled') setPresets(scenarioResult.value);
    if (customResult.status === 'fulfilled') setCustomScenarios(customResult.value);
    if (historyResult.status === 'fulfilled') setHistory(historyResult.value);
    if (draftResult.status === 'fulfilled') {
      setDraft(activeSessionDraft(draftResult.value, Date.now()));
    } else {
      setDraft(null);
    }
    if (quotaResult.status === 'rejected' && scenarioResult.status === 'rejected') {
      setLoadError(true);
    } else {
      setLoadError(false);
    }
    hasLoadedRef.current = true;
    setLoading(false);
  }, [lang]);

  useFocusEffect(
    useCallback(() => {
      void load();
      return () => {
        loadRequestRef.current += 1;
      };
    }, [load])
  );

  const allScenarios = useMemo(
    () => [...presets, ...customScenarios, ...ENGLISH_SCENARIOS],
    [customScenarios, presets]
  );

  const draftScenario = useMemo(
    () => (draft ? allScenarios.find((item) => item.id === draft.scenarioId) ?? null : null),
    [allScenarios, draft]
  );

  const start = (scenario: CoachScenario) => {
    if (!quota) {
      toast(t('coachLoadFailed'));
      return;
    }
    const check = canStartCoach({ quota, scenario });
    if (!check.ok) {
      // 不能静默 return：用户点了没反应会以为 App 卡住。
      // LLM 未配置是**新装环境的默认状态**，必须给出可执行的解释。
      toast(t(check.reason === 'llm' ? 'coachUnavailableLLM' : 'coachQuotaTitle'));
      return;
    }
    router.push({
      pathname: '/rehearse/session',
      params: { scenarioId: scenario.id, source: scenario.source },
    });
  };

  const resumeDraft = () => {
    if (!draft) return;
    if (quota && draftScenario) {
      const check = canStartCoach({ quota, scenario: draftScenario });
      if (!check.ok) {
        toast(t(check.reason === 'llm' ? 'coachUnavailableLLM' : 'coachQuotaTitle'));
        return;
      }
    }
    router.push({
      pathname: '/rehearse/session',
      params: {
        scenarioId: draft.scenarioId,
        source: draftScenario?.source ?? draft.source ?? 'preset',
        ...(draft.interviewKind ? { interviewKind: draft.interviewKind } : {}),
      },
    });
  };

  const discardDraft = async () => {
    animateNextLayout(reduceMotion);
    setDraft(null);
    await clearSessionDraft().catch(() => undefined);
    toast(t('coachDraftDiscarded'));
  };

  const copyToMine = async (scenario: CoachScenario) => {
    const copy: CoachScenario = {
      ...scenario,
      id: `custom_${Date.now()}_${Math.random().toString(36).slice(2, 8)}`,
      source: 'custom',
      title: `${scenario.title} · ${t('coachCopySuffix')}`,
    };
    await saveCustomScenario(copy);
    toast(t('coachCopiedToEditor'));
    router.push({ pathname: '/rehearse/editor', params: { scenarioId: copy.id } });
  };

  const editScenario = (scenarioId: string) => {
    router.push({ pathname: '/rehearse/editor', params: { scenarioId } });
  };

  const removeCustomScenario = async (scenario: CoachScenario) => {
    const ok = await confirmAsync(t('coachDelete'), scenario.title);
    if (!ok) return;
    await deleteCustomScenario(scenario.id);
    animateNextLayout(reduceMotion);
    setCustomScenarios((items) => items.filter((item) => item.id !== scenario.id));
    if (draft?.scenarioId === scenario.id) {
      setDraft(null);
      await clearSessionDraft().catch(() => undefined);
    }
    toast(t('coachScenarioDeleted'));
  };

  const startReason = quota ? canStartCoach({ quota, scenario: presets[0] }) : null;
  // ⚠️ `canStartCoach` 回答的是「能不能**开始一次演练**」，不是「能不能**看这个页面**」。
  // 早先把它当成页面级开关，导致 LLM 没配（新装环境的默认状态）时整页被
  // UnavailableState 替换 —— 连 14 个预置场景和「AI 面试官」入口都看不到。
  // 现在页面级只保留「加载失败」，其余原因降级成一条横幅 + 点击时的 toast。
  const blockedReason: 'quota' | 'llm' | null =
    quota && startReason && !startReason.ok ? startReason.reason : null;
  const available = !!quota && !blockedReason;
  const featuredPreset = useMemo(
    () =>
      presets.find((scenario) => scenario.id === 'standup_update') ??
      presets.find((scenario) => !scenario.id.startsWith('interview_')) ??
      null,
    [presets]
  );
  const libraryPresets = presets.filter(
    (scenario) => !scenario.id.startsWith('interview_')
  );
  const groups = groupScenarios(libraryPresets);
  const unavailableKind = loadError ? 'network' : null;

  const draftTitle = draft
    ? draftScenario?.title ?? draft.scenarioTitle ?? draft.scenarioId.replace(/_/g, ' ')
    : '';
  const draftModeLabel = draft
    ? draft.interviewKind
      ? t('coachFilterInterview')
      : draft.mode === 'immersion'
        ? t('coachImmersion')
        : t('coachFeedbackMode')
    : '';
  const draftProgressText = draft
    ? draftScenario?.max_turns
      ? t('coachDraftProgress', {
          current: draft.turnIndex,
          total: draftScenario.max_turns,
        })
      : t('coachDraftProgressPlain', { current: draft.turnIndex })
    : '';
  const showDraftHero = !!draft;
  const showFeaturedHero = !showDraftHero && !!featuredPreset;
  const heroTitle = showDraftHero ? draftTitle : featuredPreset?.title ?? '';
  const heroDescription = showDraftHero
    ? draftScenario?.description ?? ''
    : featuredPreset?.description ?? '';

  return (
    <SafeAreaView style={[styles.container, { backgroundColor: c.paper }]} edges={['top']}>
      <View style={[styles.tabHead, { borderBottomColor: c.divider }]}>
        <View style={styles.tabHeadCopy}>
          <Text style={[styles.tabTitle, { color: c.ink, fontFamily: serif }]}>
            {t('coachPageTitle')}
          </Text>
          <Text numberOfLines={2} style={[styles.tabSubtitle, { color: c.inkMuted }]}>
            {t('appDesc')}
          </Text>
        </View>
        <View
          style={[
            styles.quotaPill,
            { backgroundColor: c.card, borderColor: c.border },
          ]}
        >
          {!quota ? (
            <Text style={[styles.quotaText, { color: c.inkMuted }]}>—</Text>
          ) : quotaLabel(quota) === 'unlimited' ? (
            <Text style={[styles.quotaLabel, { color: c.inkMuted }]}>
              {t('coachUnlimited')}
            </Text>
          ) : (
            <>
              <Text style={[styles.quotaLabel, { color: c.inkMuted }]}>
                {t('coachToday')}
              </Text>
              <Text style={[styles.quotaStrong, { color: c.ink }]}>
                {quota.remaining ?? 0}
              </Text>
              <Text style={[styles.quotaLimit, { color: c.inkMuted }]}>
                / {quota.limit}
              </Text>
            </>
          )}
        </View>
      </View>

      {loading ? (
        <ActivityIndicator color={c.accent} style={styles.center} />
      ) : unavailableKind ? (
        <UnavailableState
          kind={unavailableKind}
          resetsAt={quota?.resets_at}
          quota={quota ?? undefined}
          onRetry={() => void load()}
          onHistory={() => router.push('/history')}
        />
      ) : (
        <ScrollView contentContainerStyle={styles.body} showsVerticalScrollIndicator={false}>

          {/* 不可用的原因只影响「开始」，不影响「看」——所以是一条横幅，不是整页空态。 */}
          {blockedReason === 'llm' ? (
            <Reveal>
              <View style={[styles.notice, { backgroundColor: c.accentLight }]}>
                <View style={styles.noticeHead}>
                  <CoachGlyph name="alert" color={c.accent} size={16} />
                  <Text style={[styles.noticeTitle, { color: c.accent }]}>
                    {t('coachUnavailableLLM')}
                  </Text>
                </View>
                <Text style={[styles.noticeDesc, { color: c.inkMuted }]}>
                  {t('coachUnavailableLLMDesc')}
                </Text>
              </View>
            </Reveal>
          ) : null}

          {showDraftHero || showFeaturedHero ? (
            <Reveal delay={blockedReason === 'llm' ? 30 : 0}>
              <View
                testID={showDraftHero ? 'coach-draft-card' : undefined}
                style={[styles.heroCard, { backgroundColor: c.card, borderColor: c.border }]}
              >
                <View style={styles.heroTop}>
                  <View style={styles.heroStatus}>
                    {showDraftHero ? (
                      <PulseDot color={c.accent} reduceMotion={reduceMotion} />
                    ) : (
                      <View style={[styles.statusDot, { backgroundColor: c.accent }]} />
                    )}
                    <Text style={[styles.heroStatusText, { color: c.accent }]}>
                      {showDraftHero ? t('coachResumeDraftLabel') : t('coachRecommended')}
                    </Text>
                  </View>
                  {showDraftHero ? (
                    <MotionPressable
                      testID="coach-draft-discard"
                      accessibilityRole="button"
                      accessibilityLabel={t('coachDiscardDraft')}
                      hitSlop={10}
                      onPress={() => void discardDraft()}
                      style={[styles.heroDismiss, { backgroundColor: c.inputBg }]}
                      scaleTo={0.9}
                    >
                      <CoachGlyph name="close" color={c.inkMuted} size={16} />
                    </MotionPressable>
                  ) : null}
                </View>

                <View style={styles.heroMain}>
                  <View style={styles.heroCopy}>
                    <Text
                      numberOfLines={2}
                      adjustsFontSizeToFit
                      minimumFontScale={0.86}
                      style={[styles.heroTitle, { color: c.ink, fontFamily: serif }]}
                    >
                      {heroTitle}
                    </Text>
                    {heroDescription ? (
                      <Text
                        numberOfLines={2}
                        style={[styles.heroDesc, { color: c.inkMuted }]}
                      >
                        {heroDescription}
                      </Text>
                    ) : null}
                    <View style={styles.heroMeta}>
                      {showDraftHero ? (
                        <>
                          <HeroMeta icon="clock" text={draftProgressText} color={c.inkMuted} />
                          <HeroMeta icon="spark" text={draftModeLabel} color={c.inkMuted} />
                        </>
                      ) : featuredPreset ? (
                        <>
                          <HeroMeta
                            icon="speaker"
                            text={featuredPreset.persona.accent ?? featuredPreset.language}
                            color={c.inkMuted}
                          />
                          <HeroMeta
                            icon="clock"
                            text={t('coachTurns', { count: featuredPreset.max_turns })}
                            color={c.inkMuted}
                          />
                        </>
                      ) : null}
                    </View>
                    {showDraftHero && draft?.pendingText ? (
                      <View style={[styles.pendingBadge, { backgroundColor: c.accentLight }]}>
                        <Text style={[styles.pendingText, { color: c.accent }]}>
                          {t('coachDraftPendingReply')}
                        </Text>
                      </View>
                    ) : null}
                  </View>
                  <VoiceStage accent={c.accent} wash={c.accentLight} />
                </View>

                <MotionPressable
                  testID={showDraftHero ? 'coach-resume-draft' : 'coach-start-featured'}
                  accessibilityRole="button"
                  accessibilityLabel={`${showDraftHero ? t('coachResumeAction') : t('coachStart')}: ${heroTitle}`}
                  onPress={() => {
                    if (showDraftHero) {
                      resumeDraft();
                    } else if (featuredPreset) {
                      start(featuredPreset);
                    }
                  }}
                  style={[styles.heroCta, { backgroundColor: c.buttonBg }]}
                >
                  <Text style={[styles.heroCtaText, { color: c.buttonText }]}>
                    {showDraftHero ? t('coachResumeAction') : t('coachStart')}
                  </Text>
                  <CoachGlyph name="arrowRight" color={c.buttonText} size={17} />
                </MotionPressable>
              </View>
            </Reveal>
          ) : null}

          <Reveal delay={80}>
            <HomeHeading title={t('coachWaysToPractice')} />
            <MotionPressable
              accessibilityRole="button"
              onPress={() => router.push('/rehearse/material')}
              style={[styles.primaryMode, { backgroundColor: c.card, borderColor: c.border }]}
            >
              <View style={[styles.primaryModeIcon, { backgroundColor: c.accentLight }]}>
                <CoachGlyph name="person" color={c.accent} size={22} />
              </View>
              <View style={styles.primaryModeBody}>
                <Text style={[styles.primaryModeTitle, { color: c.ink }]}>
                  {t('coachInterviewTitle')}
                </Text>
                <Text
                  numberOfLines={2}
                  style={[styles.primaryModeDesc, { color: c.inkMuted }]}
                >
                  {t('coachInterviewIntro')}
                </Text>
              </View>
              <View style={[styles.primaryModeArrow, { borderColor: c.border }]}>
                <CoachGlyph name="arrowRight" color={c.accent} size={16} />
              </View>
            </MotionPressable>

            <View style={styles.modeGrid}>
              <MotionPressable
                accessibilityRole="button"
                onPress={() => router.push('/rehearse/english')}
                style={[styles.modeTile, { backgroundColor: c.card, borderColor: c.border }]}
              >
                <View style={styles.modeTileTop}>
                  <View style={[styles.modeTileIcon, { backgroundColor: c.accentLight }]}>
                    <CoachGlyph name="chat" color={c.accent} size={20} />
                  </View>
                  <CoachGlyph name="arrowRight" color={c.accent} size={15} />
                </View>
                <View style={styles.modeTileBody}>
                  <Text numberOfLines={2} style={[styles.modeTileTitle, { color: c.ink }]}>
                    {t('englishLearningTitle')}
                  </Text>
                  <Text numberOfLines={2} style={[styles.modeTileDesc, { color: c.inkMuted }]}>
                    {t('englishLearningDesc')}
                  </Text>
                </View>
              </MotionPressable>

              <MotionPressable
                accessibilityRole="button"
                onPress={() => router.push('/rehearse/podcast')}
                style={[styles.modeTile, { backgroundColor: c.card, borderColor: c.border }]}
              >
                <View style={styles.modeTileTop}>
                  <View style={[styles.modeTileIcon, { backgroundColor: c.accentLight }]}>
                    <CoachGlyph name="speaker" color={c.accent} size={20} />
                  </View>
                  <CoachGlyph name="arrowRight" color={c.accent} size={15} />
                </View>
                <View style={styles.modeTileBody}>
                  <Text numberOfLines={2} style={[styles.modeTileTitle, { color: c.ink }]}>
                    {t('podcastTitle')}
                  </Text>
                  <Text numberOfLines={2} style={[styles.modeTileDesc, { color: c.inkMuted }]}>
                    {t('podcastEntryDesc')}
                  </Text>
                </View>
              </MotionPressable>
            </View>
          </Reveal>

          {groups.length > 0 ? (
            <Reveal delay={140}>
              <HomeHeading title={t('coachScenarioLibrary')} />
              {groups.map((group, groupIndex) => (
                <View
                  key={group.category}
                  style={[
                    styles.categoryBlock,
                    groupIndex === 0 ? styles.firstCategoryBlock : null,
                  ]}
                >
                  <HomeCategoryLabel label={t(CATEGORY_LABEL[group.category])} />
                  <CoachGroup>
                    {group.items
                      .slice()
                      .sort(
                        (a, b) =>
                          (SCENARIO_ORDER[a.id] ?? Number.MAX_SAFE_INTEGER) -
                          (SCENARIO_ORDER[b.id] ?? Number.MAX_SAFE_INTEGER)
                      )
                      .map((scenario) => (
                        <CoachRow
                          key={scenario.id}
                          icon={SCENARIO_ICONS[scenario.id] ?? 'chat'}
                          title={scenario.title}
                          subtitle={scenario.description}
                          meta={`${scenario.persona.accent ?? scenario.language} · ${t('coachTurns', {
                            count: scenario.max_turns,
                          })}`}
                          badge={
                            scenario.id === 'standup_update'
                              ? t('coachRecommended')
                              : undefined
                          }
                          onPress={() => start(scenario)}
                          right={
                            <CoachRowAction
                              testID={`coach-copy-${scenario.id}`}
                              icon="copy"
                              label={`${t('coachCopyCustomize')}: ${scenario.title}`}
                              onPress={() => void copyToMine(scenario)}
                            />
                          }
                        />
                      ))}
                  </CoachGroup>
                </View>
              ))}
            </Reveal>
          ) : null}

          <Reveal delay={200}>
            <HomeHeading title={t('coachMyScenarios')} />
            {customScenarios.length > 0 ? (
              <CoachGroup>
                {customScenarios.map((scenario) => (
                  <CoachRow
                    key={scenario.id}
                    icon={SCENARIO_ICONS[scenario.id] ?? 'chat'}
                    title={scenario.title}
                    subtitle={scenario.description}
                    meta={`${scenario.persona.accent ?? scenario.language} · ${t('coachTurns', {
                      count: scenario.max_turns,
                    })}`}
                    onPress={() => (available ? start(scenario) : undefined)}
                    right={
                      <>
                        <CoachRowAction
                          testID={`coach-edit-${scenario.id}`}
                          icon="edit"
                          label={`${t('coachEditScenario')}: ${scenario.title}`}
                          onPress={() => editScenario(scenario.id)}
                        />
                        <CoachRowAction
                          testID={`coach-delete-${scenario.id}`}
                          icon="trash"
                          label={`${t('coachDeleteScenario')}: ${scenario.title}`}
                          onPress={() => void removeCustomScenario(scenario)}
                        />
                      </>
                    }
                  />
                ))}
                <MotionPressable
                  accessibilityRole="button"
                  onPress={() => router.push('/rehearse/editor')}
                  style={styles.addRow}
                >
                  <View style={[styles.addIcon, { backgroundColor: c.accentLight }]}>
                    <CoachGlyph name="plus" color={c.accent} size={17} />
                  </View>
                  <Text style={[styles.addText, { color: c.accent }]}>
                    {t('coachNewScenario')}
                  </Text>
                </MotionPressable>
              </CoachGroup>
            ) : (
              <MotionPressable
                accessibilityRole="button"
                onPress={() => router.push('/rehearse/editor')}
                style={[
                  styles.emptyCustomCard,
                  { backgroundColor: c.card, borderColor: c.border },
                ]}
              >
                <View style={[styles.emptyCustomIcon, { backgroundColor: c.accentLight }]}>
                  <CoachGlyph name="plus" color={c.accent} size={20} />
                </View>
                <View style={styles.emptyCustomBody}>
                  <Text style={[styles.emptyCustomTitle, { color: c.ink }]}>
                    {t('coachNewScenario')}
                  </Text>
                  <Text
                    numberOfLines={3}
                    style={[styles.emptyCustomDesc, { color: c.inkMuted }]}
                  >
                    {t('coachNoCustomScenarios')}
                  </Text>
                </View>
                <CoachGlyph name="arrowRight" color={c.accent} size={16} />
              </MotionPressable>
            )}
          </Reveal>

          <Reveal delay={260}>
            <HomeHeading
              title={t('coachRecentPractice')}
              action={
                history.length > 0 ? (
                  <MotionPressable
                    accessibilityRole="button"
                    hitSlop={8}
                    onPress={() => router.push('/history')}
                    style={styles.sectionAction}
                  >
                    <Text style={[styles.sectionActionText, { color: c.accent }]}>
                      {t('coachViewAll')}
                    </Text>
                    <CoachGlyph name="arrowRight" color={c.accent} size={13} />
                  </MotionPressable>
                ) : undefined
              }
            />
            {history.length === 0 ? (
              <View style={[styles.historyEmpty, { borderTopColor: c.divider }]}>
                <Text style={[styles.historyEmptyTitle, { color: c.inkLight }]}>
                  {t('coachNoHistory')}
                </Text>
                <Text style={[styles.historyEmptyHint, { color: c.inkMuted }]}>
                  {t('coachStartHint')}
                </Text>
              </View>
            ) : (
              <CoachGroup>
                {history.slice(0, 4).map((record) => (
                  <CoachRow
                    key={record.id}
                    plain
                    icon="history"
                    title={resolveScenarioTitle(
                      record.scenarioId,
                      record.scenarioTitle,
                      allScenarios
                    )}
                    meta={`${t('coachTurns', {
                      count: record.summary.stats.turns,
                    })} · ${record.summary.stats.corrections} ${t('coachCorrectionsInline')}`}
                    onPress={() =>
                      router.push({
                        pathname: '/rehearse/summary',
                        params: { record: JSON.stringify(record) },
                      })
                    }
                  />
                ))}
              </CoachGroup>
            )}
          </Reveal>
        </ScrollView>
      )}
    </SafeAreaView>
  );
}

function HomeHeading({ title, action }: { title: string; action?: ReactNode }) {
  const { theme } = useTheme();
  const c = theme.colors;
  return (
    <View style={styles.sectionHead}>
      <Text style={[styles.sectionTitle, { color: c.ink, fontFamily: serif }]}>
        {title}
      </Text>
      <View style={[styles.sectionRule, { backgroundColor: c.divider }]} />
      {action}
    </View>
  );
}

function HomeCategoryLabel({ label }: { label: string }) {
  const { theme } = useTheme();
  const c = theme.colors;
  return (
    <View style={styles.categoryHead}>
      <Text style={[styles.categoryText, { color: c.inkMuted }]}>{label}</Text>
      <View style={[styles.categoryRule, { backgroundColor: c.divider }]} />
    </View>
  );
}

function HeroMeta({
  icon,
  text,
  color,
}: {
  icon: CoachGlyphName;
  text: string;
  color: string;
}) {
  return (
    <View style={styles.heroMetaItem}>
      <CoachGlyph name={icon} color={color} size={13} />
      <Text style={[styles.heroMetaText, { color }]}>{text}</Text>
    </View>
  );
}

function VoiceStage({ accent, wash }: { accent: string; wash: string }) {
  return (
    <View style={styles.voiceStage} pointerEvents="none">
      <View style={[styles.voiceRingOuter, { borderColor: accent, opacity: 0.16 }]} />
      <View style={[styles.voiceRingMid, { borderColor: accent, opacity: 0.28 }]} />
      <View style={[styles.voiceCore, { backgroundColor: wash }]}>
        <CoachGlyph name="mic" color={accent} size={24} />
      </View>
    </View>
  );
}

function PulseDot({ color, reduceMotion }: { color: string; reduceMotion: boolean }) {
  const pulse = useRef(new Animated.Value(0)).current;

  useEffect(() => {
    if (reduceMotion) {
      pulse.setValue(0);
      return;
    }
    const loop = Animated.loop(
      Animated.sequence([
        Animated.timing(pulse, {
          toValue: 1,
          duration: 1200,
          easing: Easing.out(Easing.quad),
          useNativeDriver: true,
        }),
        Animated.timing(pulse, {
          toValue: 0,
          duration: 0,
          useNativeDriver: true,
        }),
      ])
    );
    loop.start();
    return () => loop.stop();
  }, [pulse, reduceMotion]);

  return (
    <View style={styles.statusDotWrap} pointerEvents="none">
      <Animated.View
        style={[
          styles.statusDotHalo,
          {
            backgroundColor: color,
            opacity: pulse.interpolate({
              inputRange: [0, 1],
              outputRange: [0.38, 0],
            }),
            transform: [
              {
                scale: pulse.interpolate({
                  inputRange: [0, 1],
                  outputRange: [1, 2.4],
                }),
              },
            ],
          },
        ]}
      />
      <View style={[styles.statusDot, { backgroundColor: color }]} />
    </View>
  );
}

const styles = StyleSheet.create({
  container: { flex: 1 },
  tabHead: {
    width: '100%',
    maxWidth: 760,
    alignSelf: 'center',
    paddingHorizontal: 20,
    paddingTop: 10,
    paddingBottom: 16,
    flexDirection: 'row',
    alignItems: 'flex-start',
    gap: 12,
    borderBottomWidth: StyleSheet.hairlineWidth,
  },
  tabHeadCopy: { flex: 1, minWidth: 0 },
  tabTitle: { fontSize: 28, fontWeight: '700', lineHeight: 34, letterSpacing: 0.1 },
  tabSubtitle: { fontSize: 12.5, lineHeight: 18, marginTop: 4 },
  quotaPill: {
    marginTop: 4,
    flexDirection: 'row',
    alignItems: 'baseline',
    gap: 4,
    borderWidth: 1,
    borderRadius: 999,
    paddingHorizontal: 11,
    paddingVertical: 6,
    flexShrink: 0,
  },
  quotaLabel: { fontSize: 10.5, fontWeight: 600, letterSpacing: 0.2 },
  quotaStrong: { fontSize: 14, fontWeight: '700', fontVariant: ['tabular-nums'] },
  quotaLimit: { fontSize: 11, fontVariant: ['tabular-nums'] },
  quotaText: { fontSize: 11, fontVariant: ['tabular-nums'] },
  center: { flex: 1, alignItems: 'center', justifyContent: 'center' },
  body: {
    width: '100%',
    maxWidth: 760,
    alignSelf: 'center',
    paddingHorizontal: 20,
    paddingTop: 18,
    paddingBottom: 150,
  },
  notice: { borderRadius: 16, padding: 14, marginBottom: 14 },
  noticeHead: { flexDirection: 'row', alignItems: 'center', gap: 7 },
  noticeTitle: { flex: 1, fontSize: 13, fontWeight: '700', lineHeight: 19 },
  noticeDesc: { fontSize: 12, lineHeight: 18, marginTop: 6 },
  heroCard: {
    borderWidth: 1,
    borderRadius: 24,
    borderCurve: 'continuous',
    padding: 18,
    gap: 16,
    overflow: 'hidden',
  },
  heroTop: {
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
    minHeight: 32,
  },
  heroStatus: { flexDirection: 'row', alignItems: 'center', gap: 8 },
  heroStatusText: { fontSize: 11.5, fontWeight: '700', letterSpacing: 0.4 },
  statusDotWrap: {
    width: 8,
    height: 8,
    alignItems: 'center',
    justifyContent: 'center',
  },
  statusDotHalo: {
    position: 'absolute',
    width: 6,
    height: 6,
    borderRadius: 3,
  },
  statusDot: { width: 6, height: 6, borderRadius: 3 },
  heroDismiss: {
    width: 32,
    height: 32,
    borderRadius: 16,
    alignItems: 'center',
    justifyContent: 'center',
  },
  heroMain: { flexDirection: 'row', alignItems: 'center', gap: 10 },
  heroCopy: { flex: 1, minWidth: 0 },
  heroTitle: { fontSize: 23, fontWeight: '700', lineHeight: 29, letterSpacing: 0.1 },
  heroDesc: { fontSize: 12.5, lineHeight: 19, marginTop: 6 },
  heroMeta: {
    flexDirection: 'row',
    flexWrap: 'wrap',
    alignItems: 'center',
    gap: 12,
    marginTop: 12,
  },
  heroMetaItem: { flexDirection: 'row', alignItems: 'center', gap: 5 },
  heroMetaText: { fontSize: 11.5, fontVariant: ['tabular-nums'] },
  pendingBadge: {
    alignSelf: 'flex-start',
    borderRadius: 999,
    paddingHorizontal: 10,
    paddingVertical: 4,
    marginTop: 10,
  },
  pendingText: { fontSize: 11, fontWeight: '600' },
  voiceStage: {
    width: 70,
    height: 70,
    alignItems: 'center',
    justifyContent: 'center',
    flexShrink: 0,
  },
  voiceRingOuter: {
    position: 'absolute',
    width: 70,
    height: 70,
    borderRadius: 35,
    borderWidth: 1,
  },
  voiceRingMid: {
    position: 'absolute',
    width: 56,
    height: 56,
    borderRadius: 28,
    borderWidth: 1,
  },
  voiceCore: {
    width: 42,
    height: 42,
    borderRadius: 21,
    alignItems: 'center',
    justifyContent: 'center',
  },
  heroCta: {
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'center',
    gap: 8,
    minHeight: 48,
    borderRadius: 14,
    borderCurve: 'continuous',
    paddingHorizontal: 16,
  },
  heroCtaText: { fontSize: 14.5, fontWeight: '700' },
  sectionHead: {
    marginTop: 26,
    marginBottom: 12,
    paddingHorizontal: 2,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 10,
  },
  sectionTitle: { fontSize: 18, fontWeight: '700', lineHeight: 24 },
  sectionRule: { flex: 1, height: StyleSheet.hairlineWidth },
  sectionAction: { flexDirection: 'row', alignItems: 'center', gap: 3 },
  sectionActionText: { fontSize: 12, fontWeight: '600' },
  primaryMode: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 13,
    borderWidth: 1,
    borderRadius: 18,
    borderCurve: 'continuous',
    padding: 15,
  },
  primaryModeIcon: {
    width: 44,
    height: 44,
    borderRadius: 13,
    alignItems: 'center',
    justifyContent: 'center',
    flexShrink: 0,
  },
  primaryModeBody: { flex: 1, minWidth: 0 },
  primaryModeTitle: { fontSize: 16, fontWeight: '600' },
  primaryModeDesc: { fontSize: 12, lineHeight: 18, marginTop: 4 },
  primaryModeArrow: {
    width: 32,
    height: 32,
    borderRadius: 16,
    borderWidth: 1,
    alignItems: 'center',
    justifyContent: 'center',
    flexShrink: 0,
  },
  modeGrid: {
    flexDirection: 'row',
    alignItems: 'stretch',
    gap: 10,
    marginTop: 10,
  },
  modeTile: {
    flex: 1,
    minWidth: 0,
    minHeight: 142,
    borderWidth: 1,
    borderRadius: 16,
    borderCurve: 'continuous',
    padding: 14,
  },
  modeTileTop: {
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
  },
  modeTileIcon: {
    width: 36,
    height: 36,
    borderRadius: 11,
    alignItems: 'center',
    justifyContent: 'center',
  },
  modeTileBody: { marginTop: 14 },
  modeTileTitle: { fontSize: 14.5, fontWeight: '600', lineHeight: 20 },
  modeTileDesc: { fontSize: 11.5, lineHeight: 17, marginTop: 4 },
  categoryBlock: { marginTop: 18 },
  firstCategoryBlock: { marginTop: 0 },
  categoryHead: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 8,
    marginBottom: 8,
    paddingHorizontal: 2,
  },
  categoryText: { fontSize: 12, fontWeight: '700', letterSpacing: 0.3 },
  categoryRule: { flex: 1, height: StyleSheet.hairlineWidth },
  addRow: {
    minHeight: 56,
    paddingHorizontal: 13,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 10,
  },
  addIcon: {
    width: 30,
    height: 30,
    borderRadius: 10,
    alignItems: 'center',
    justifyContent: 'center',
  },
  addText: { fontSize: 13.5, fontWeight: '600' },
  emptyCustomCard: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
    borderWidth: 1,
    borderRadius: 16,
    borderCurve: 'continuous',
    padding: 14,
  },
  emptyCustomIcon: {
    width: 40,
    height: 40,
    borderRadius: 12,
    alignItems: 'center',
    justifyContent: 'center',
    flexShrink: 0,
  },
  emptyCustomBody: { flex: 1, minWidth: 0 },
  emptyCustomTitle: { fontSize: 14.5, fontWeight: '600' },
  emptyCustomDesc: { fontSize: 11.8, lineHeight: 17, marginTop: 3 },
  historyEmpty: {
    borderTopWidth: StyleSheet.hairlineWidth,
    paddingTop: 16,
    paddingBottom: 10,
    marginHorizontal: 2,
    gap: 4,
  },
  historyEmptyTitle: { fontSize: 13.5, fontWeight: '600' },
  historyEmptyHint: { fontSize: 12, lineHeight: 18 },
});
