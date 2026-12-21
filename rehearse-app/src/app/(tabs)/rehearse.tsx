import { useFocusEffect, useRouter } from 'expo-router';
import { useCallback, useMemo, useRef, useState } from 'react';
import {
  ActivityIndicator,
  ScrollView,
  StyleSheet,
  Text,
  View,
  useWindowDimensions,
  type NativeScrollEvent,
  type NativeSyntheticEvent,
} from 'react-native';
import { SafeAreaView, useSafeAreaInsets } from 'react-native-safe-area-context';
import { MotionPressable } from '../../components/MotionPressable';
import { Reveal } from '../../components/Reveal';
import { CoachGlyph, type CoachGlyphName } from '../../components/rehearse/CoachUi';
import {
  HomeBackdrop,
  HomeBottomFade,
  HomeDiorama,
} from '../../components/rehearse/HomeDiorama';
import {
  BrandMark,
  DashedRule,
  HeroTitle,
  JournalCard,
  MetaChip,
  ModeTile,
  PulseDot,
  QuotaPill,
  RowIconButton,
  RouteProgress,
  ScenarioRow,
  SectionHeading,
} from '../../components/rehearse/HomeCozyUi';
import { UnavailableState } from '../../components/rehearse/UnavailableState';
import { getHomeColors, type CozyPalette } from '../../lib/cozy-theme';
import { ENGLISH_SCENARIOS } from '../../lib/english-learning-data';
import { tabBarClearance } from '../../lib/navigation-contract';
import { getCoachQuota, listCoachScenarios } from '../../lib/rehearse-api-runtime';
import { resolveScenarioTitle } from '../../lib/rehearse-history';
import {
  canStartCoach,
  groupScenarios,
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
  CoachCategory,
  CoachHistoryRecord,
  CoachQuotaStatus,
  CoachScenario,
  CoachSessionDraft,
} from '../../lib/rehearse-types';
import { useI18n } from '../../lib/i18n';
import { animateNextLayout, useReducedMotion } from '../../lib/motion';
import { useTheme } from '../../lib/theme-context';
import { confirmAsync, useToast } from '../../lib/toast';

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

/** 首页场景库的展示顺序：日常协作放第一，面试演练由 AI 面试官入口承担。 */
const HOME_CATEGORY_ORDER: CoachCategory[] = ['daily', 'hard_talk', 'pitch', 'interview'];
const MONTHS_EN = [
  'JAN',
  'FEB',
  'MAR',
  'APR',
  'MAY',
  'JUN',
  'JUL',
  'AUG',
  'SEP',
  'OCT',
  'NOV',
  'DEC',
];

function formatJournalDate(iso: string, lang: string): string {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return '';
  const month = date.getMonth();
  const day = String(date.getDate()).padStart(2, '0');
  const year = date.getFullYear();
  if (lang === 'zh-CN') return `${month + 1}月${date.getDate()}日 · ${year}`;
  return `${MONTHS_EN[month]} ${day} · ${year}`;
}

function getCategoryTint(
  category: CoachCategory,
  colors: CozyPalette
): { bg: string; fg: string } {
  switch (category) {
    case 'interview':
      return { bg: colors.accentSoft, fg: colors.accentDeep };
    case 'pitch':
      return { bg: colors.violetSoft, fg: colors.violetDeep };
    case 'hard_talk':
      return { bg: colors.amberSoft, fg: colors.amberDeep };
    default:
      return { bg: colors.skySoft, fg: colors.skyDeep };
  }
}

export default function CoachScreen() {
  const router = useRouter();
  const { t, lang } = useI18n();
  const { theme } = useTheme();
  const toast = useToast();
  const reduceMotion = useReducedMotion();
  const { fontScale } = useWindowDimensions();
  const insets = useSafeAreaInsets();
  const cozy = getHomeColors(theme.name);
  const isLargeText = fontScale >= 1.3;
  const [quota, setQuota] = useState<CoachQuotaStatus | null>(null);
  const [presets, setPresets] = useState<CoachScenario[]>([]);
  const [customScenarios, setCustomScenarios] = useState<CoachScenario[]>([]);
  const [history, setHistory] = useState<CoachHistoryRecord[]>([]);
  const [draft, setDraft] = useState<CoachSessionDraft | null>(null);
  const [selectedCategory, setSelectedCategory] = useState<CoachCategory | null>(null);
  const [compactHeader, setCompactHeader] = useState(false);
  const [loading, setLoading] = useState(true);
  const [loadError, setLoadError] = useState(false);
  const hasLoadedRef = useRef(false);
  const loadRequestRef = useRef(0);

  const onScroll = useCallback((event: NativeSyntheticEvent<NativeScrollEvent>) => {
    const next = event.nativeEvent.contentOffset.y > 28;
    setCompactHeader((prev) => (prev === next ? prev : next));
  }, []);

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
  const homeGroups = [...groups].sort(
    (a, b) =>
      HOME_CATEGORY_ORDER.indexOf(a.category) - HOME_CATEGORY_ORDER.indexOf(b.category)
  );
  const activeGroup =
    homeGroups.find((group) => group.category === selectedCategory) ??
    homeGroups[0] ??
    null;
  const activeScenarios = activeGroup
    ? activeGroup.items
        .slice()
        .sort(
          (a, b) =>
            (SCENARIO_ORDER[a.id] ?? Number.MAX_SAFE_INTEGER) -
            (SCENARIO_ORDER[b.id] ?? Number.MAX_SAFE_INTEGER)
        )
    : [];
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
  const featuredCategoryLabel = featuredPreset
    ? t(CATEGORY_LABEL[featuredPreset.category])
    : '';
  const featuredTint = getCategoryTint(featuredPreset?.category ?? 'daily', cozy);
  const featuredPersona = featuredPreset
    ? [featuredPreset.persona.name, featuredPreset.persona.role]
        .filter(Boolean)
        .join(' · ') ||
      featuredPreset.persona.accent ||
      featuredPreset.language
    : '';
  const featuredInitial =
    featuredPreset?.persona.name?.trim().charAt(0).toUpperCase() ?? '';
  const draftRouteTotal = draftScenario?.max_turns ?? 0;
  const draftRouteNodes =
    draftRouteTotal > 0 ? Math.min(Math.max(draftRouteTotal, 1), 10) : 0;
  const draftRouteFilled =
    draftRouteNodes > 0
      ? Math.min(
          draftRouteNodes,
          Math.round((Math.max(0, draft?.turnIndex ?? 0) / draftRouteTotal) * draftRouteNodes)
        )
      : 0;

  const masthead = (
    <View style={[styles.homeHead, isLargeText && styles.homeHeadLarge]}>
      <View style={styles.brand}>
        <BrandMark colors={cozy} />
        <View style={styles.brandCopy}>
          <Text style={[styles.brandName, { color: cozy.ink }]}>
            {t('coachPageTitle')}
          </Text>
          <Text style={[styles.brandSub, { color: cozy.inkMuted }]}>
            {t('appDesc')}
          </Text>
        </View>
      </View>
      <QuotaPill quota={quota} colors={cozy} />
    </View>
  );

  const bottomPad = tabBarClearance(insets.bottom) + 34;

  return (
    <SafeAreaView style={[styles.container, { backgroundColor: cozy.paper }]} edges={['top']}>
      <HomeBackdrop colors={cozy} />
      {loading ? (
        <View style={styles.stateContent}>
          {masthead}
          <ActivityIndicator color={cozy.accent} style={styles.center} />
        </View>
      ) : unavailableKind ? (
        <View style={styles.stateContent}>
          {masthead}
          <UnavailableState
            kind={unavailableKind}
            resetsAt={quota?.resets_at}
            quota={quota ?? undefined}
            onRetry={() => void load()}
            onHistory={() => router.push('/history')}
          />
        </View>
      ) : (
        <>
          <ScrollView
            style={styles.scroll}
            contentContainerStyle={{ paddingBottom: bottomPad }}
            showsVerticalScrollIndicator={false}
            onScroll={onScroll}
            scrollEventThrottle={16}
          >
            <View style={styles.contentInner}>
              {masthead}

              {blockedReason === 'llm' ? (
                <Reveal>
                  <View
                    style={[
                      styles.notice,
                      { backgroundColor: cozy.noticeBg, borderColor: cozy.noticeBorder },
                    ]}
                  >
                    <View style={styles.noticeHead}>
                      <CoachGlyph name="alert" color={cozy.amberDeep} size={16} />
                      <Text style={[styles.noticeTitle, { color: cozy.amberDeep }]}>
                        {t('coachUnavailableLLM')}
                      </Text>
                    </View>
                    <Text style={[styles.noticeDesc, { color: cozy.inkSoft }]}>
                      {t('coachUnavailableLLMDesc')}
                    </Text>
                  </View>
                </Reveal>
              ) : null}

              {showDraftHero || showFeaturedHero ? (
                <Reveal delay={blockedReason === 'llm' ? 30 : 0}>
                  <View
                    style={[
                      styles.heroShadow,
                      {
                        backgroundColor: cozy.card,
                        shadowColor: cozy.shadow,
                        shadowOpacity: cozy.shadowOpacity,
                      },
                    ]}
                  >
                    <View
                      testID={showDraftHero ? 'coach-draft-card' : undefined}
                      style={[
                        styles.heroCard,
                        { backgroundColor: cozy.card, borderColor: cozy.cardBorder },
                      ]}
                    >
                      <View style={[styles.heroArt, { backgroundColor: cozy.artFallback }]}>
                        <HomeDiorama colors={cozy} dusk={showDraftHero} />
                        <View
                          style={[
                            styles.heroBadge,
                            {
                              backgroundColor: cozy.glassBg,
                              borderColor: cozy.glassBorder,
                            },
                          ]}
                        >
                          {showDraftHero ? (
                            <PulseDot color={cozy.accent} reduceMotion={reduceMotion} />
                          ) : (
                            <CoachGlyph name="spark" color={cozy.accent} size={11} />
                          )}
                          <Text style={[styles.heroBadgeText, { color: cozy.ink }]}>
                            {showDraftHero
                              ? t('coachResumeDraftLabel')
                              : t('coachTodayPick')}
                          </Text>
                        </View>
                        {showDraftHero ? (
                          <MotionPressable
                            testID="coach-draft-discard"
                            accessibilityRole="button"
                            accessibilityLabel={t('coachDiscardDraft')}
                            hitSlop={10}
                            onPress={() => void discardDraft()}
                            style={[
                              styles.glassButton,
                              {
                                backgroundColor: cozy.glassBg,
                                borderColor: cozy.glassBorder,
                              },
                            ]}
                            scaleTo={0.9}
                          >
                            <CoachGlyph name="close" color={cozy.inkSoft} size={13.5} />
                          </MotionPressable>
                        ) : null}
                      </View>

                      <View style={styles.heroBody}>
                        <HeroTitle title={heroTitle} colors={cozy} />
                        {heroDescription ? (
                          <Text style={[styles.heroDesc, { color: cozy.inkSoft }]}>
                            {heroDescription}
                          </Text>
                        ) : null}

                        {showDraftHero && draft ? (
                          <>
                            <View style={styles.metaRow}>
                              <MetaChip
                                colors={cozy}
                                icon={
                                  <CoachGlyph
                                    name="spark"
                                    color={cozy.inkMuted}
                                    size={12}
                                  />
                                }
                                label={draftModeLabel}
                              />
                            </View>
                            <View style={styles.routeBlock}>
                              <View style={styles.routeLabels}>
                                <Text style={[styles.routeCount, { color: cozy.inkSoft }]}>
                                  {draftProgressText}
                                </Text>
                                {draft.pendingText ? (
                                  <View
                                    style={[
                                      styles.pendingPill,
                                      { backgroundColor: cozy.amberSoft },
                                    ]}
                                  >
                                    <View
                                      style={[
                                        styles.pendingDot,
                                        { backgroundColor: cozy.amber },
                                      ]}
                                    />
                                    <Text
                                      style={[
                                        styles.pendingText,
                                        { color: cozy.amberDeep },
                                      ]}
                                    >
                                      {t('coachDraftPendingReply')}
                                    </Text>
                                  </View>
                                ) : null}
                              </View>
                              {draftRouteNodes > 0 ? (
                                <RouteProgress
                                  nodes={draftRouteNodes}
                                  filled={draftRouteFilled}
                                  colors={cozy}
                                />
                              ) : null}
                            </View>
                          </>
                        ) : featuredPreset ? (
                          <View style={styles.metaRow}>
                            <MetaChip
                              colors={cozy}
                              leading={
                                <View
                                  style={[
                                    styles.avatarMini,
                                    { backgroundColor: cozy.accentSoft },
                                  ]}
                                >
                                  <Text
                                    style={[
                                      styles.avatarMiniText,
                                      { color: cozy.accentDeep },
                                    ]}
                                  >
                                    {featuredInitial}
                                  </Text>
                                </View>
                              }
                              label={featuredPersona}
                            />
                            <MetaChip
                              colors={cozy}
                              icon={
                                <CoachGlyph
                                  name="clock"
                                  color={cozy.inkMuted}
                                  size={12}
                                />
                              }
                              label={t('coachTurns', {
                                count: featuredPreset.max_turns,
                              })}
                            />
                            <MetaChip
                              colors={cozy}
                              leading={
                                <View
                                  style={[
                                    styles.categoryDot,
                                    { backgroundColor: featuredTint.fg },
                                  ]}
                                />
                              }
                              label={featuredCategoryLabel}
                            />
                          </View>
                        ) : null}

                        <View style={styles.perforation}>
                          <View
                            style={[
                              styles.notch,
                              styles.notchLeft,
                              { backgroundColor: cozy.paper },
                            ]}
                          />
                          <View
                            style={[
                              styles.notch,
                              styles.notchRight,
                              { backgroundColor: cozy.paper },
                            ]}
                          />
                          <DashedRule
                            color={cozy.perforation}
                            style={styles.perfLine}
                          />
                        </View>

                        <MotionPressable
                          testID={
                            showDraftHero ? 'coach-resume-draft' : 'coach-start-featured'
                          }
                          accessibilityRole="button"
                          accessibilityLabel={`${showDraftHero ? t('coachResumeAction') : t('coachStart')}: ${heroTitle}`}
                          onPress={() => {
                            if (showDraftHero) resumeDraft();
                            else if (featuredPreset) start(featuredPreset);
                          }}
                          style={[styles.heroCta, { backgroundColor: cozy.ctaBg }]}
                          scaleTo={0.985}
                        >
                          <Text style={[styles.heroCtaText, { color: cozy.ctaText }]}>
                            {showDraftHero
                              ? t('coachResumeContinue')
                              : t('coachStartAction')}
                          </Text>
                          <CoachGlyph
                            name="arrowRight"
                            color={cozy.ctaText}
                            size={16}
                          />
                        </MotionPressable>
                      </View>
                    </View>
                  </View>
                </Reveal>
              ) : null}

              <Reveal delay={60}>
                <SectionHeading
                  title={t('coachWaysToPractice')}
                  meta={t('coachPracticeWaysCount', { count: 3 })}
                  colors={cozy}
                  large={isLargeText}
                />
                <View style={[styles.modeRow, isLargeText && styles.modeRowLarge]}>
                  <ModeTile
                    colors={cozy}
                    wide={isLargeText}
                    icon="person"
                    iconBg={cozy.accentSoft}
                    iconColor={cozy.accentDeep}
                    background={cozy.mode1Bg}
                    title={t('coachInterviewTitle')}
                    desc={t('coachModeInterviewShort')}
                    onPress={() => router.push('/rehearse/material')}
                  />
                  <ModeTile
                    colors={cozy}
                    wide={isLargeText}
                    icon="chat"
                    iconBg={cozy.skySoft}
                    iconColor={cozy.skyDeep}
                    background={cozy.mode2Bg}
                    title={t('englishLearningTitle')}
                    desc={t('coachModeEnglishShort')}
                    onPress={() => router.push('/rehearse/english')}
                  />
                  <ModeTile
                    colors={cozy}
                    wide={isLargeText}
                    icon="speaker"
                    iconBg={cozy.violetSoft}
                    iconColor={cozy.violetDeep}
                    background={cozy.mode3Bg}
                    title={t('podcastTitle')}
                    desc={t('coachModePodcastShort')}
                    onPress={() => router.push('/rehearse/podcast')}
                  />
                </View>
              </Reveal>

              {homeGroups.length > 0 ? (
                <Reveal delay={100}>
                  <SectionHeading
                    title={t('coachScenarioLibrary')}
                    meta={t('coachScenarioCount', { count: libraryPresets.length })}
                    colors={cozy}
                    large={isLargeText}
                  />
                  <ScrollView
                    horizontal
                    showsHorizontalScrollIndicator={false}
                    contentContainerStyle={styles.chipRow}
                  >
                    {homeGroups.map((group) => {
                      const isActive = group.category === activeGroup?.category;
                      return (
                        <MotionPressable
                          key={group.category}
                          accessibilityRole="button"
                          accessibilityState={{ selected: isActive }}
                          accessibilityLabel={t(CATEGORY_LABEL[group.category])}
                          onPress={() => setSelectedCategory(group.category)}
                          scaleTo={0.95}
                          style={[
                            styles.categoryChip,
                            {
                              backgroundColor: isActive ? cozy.ink : cozy.glassBg,
                              borderColor: isActive ? cozy.ink : cozy.line,
                            },
                          ]}
                        >
                          <Text
                            style={[
                              styles.categoryChipText,
                              { color: isActive ? cozy.ctaText : cozy.inkSoft },
                            ]}
                          >
                            {t(CATEGORY_LABEL[group.category])}
                          </Text>
                        </MotionPressable>
                      );
                    })}
                  </ScrollView>

                  {activeScenarios.length > 0 ? (
                    <View
                      style={[
                        styles.listCard,
                        { backgroundColor: cozy.card, borderColor: cozy.cardBorder },
                      ]}
                    >
                      {activeScenarios.map((scenario, index) => (
                        <View
                          key={scenario.id}
                          style={
                            index > 0
                              ? [styles.listDivider, { borderTopColor: cozy.line }]
                              : null
                          }
                        >
                          <ScenarioRow
                            icon={SCENARIO_ICONS[scenario.id] ?? 'chat'}
                            tint={getCategoryTint(scenario.category, cozy)}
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
                            colors={cozy}
                            onPress={() => start(scenario)}
                            right={
                              <RowIconButton
                                testID={`coach-copy-${scenario.id}`}
                                icon="copy"
                                label={`${t('coachCopyCustomize')}: ${scenario.title}`}
                                colors={cozy}
                                onPress={() => void copyToMine(scenario)}
                              />
                            }
                          />
                        </View>
                      ))}
                    </View>
                  ) : null}
                </Reveal>
              ) : null}

              <Reveal delay={140}>
                <SectionHeading
                  title={t('coachJournalTitle')}
                  colors={cozy}
                  action={history.length > 0 ? t('coachViewAll') : undefined}
                  onAction={() => router.push('/history')}
                  actionLabel={t('coachViewAll')}
                  withArrow
                  large={isLargeText}
                />
                {history.length === 0 ? (
                  <View
                    style={[
                      styles.journalEmpty,
                      { backgroundColor: cozy.card, borderColor: cozy.cardBorder },
                    ]}
                  >
                    <View
                      style={[
                        styles.journalEmptyIcon,
                        { backgroundColor: cozy.chipBg },
                      ]}
                    >
                      <CoachGlyph name="history" color={cozy.inkMuted} size={18} />
                    </View>
                    <View style={styles.journalEmptyCopy}>
                      <Text style={[styles.journalEmptyTitle, { color: cozy.ink }]}>
                        {t('coachNoHistory')}
                      </Text>
                      <Text style={[styles.journalEmptyHint, { color: cozy.inkMuted }]}>
                        {t('coachStartHint')}
                      </Text>
                    </View>
                  </View>
                ) : (
                  <ScrollView
                    horizontal
                    showsHorizontalScrollIndicator={false}
                    contentContainerStyle={styles.journalRow}
                  >
                    {history.slice(0, 4).map((record, index) => (
                      <JournalCard
                        key={record.id}
                        colors={cozy}
                        index={index}
                        title={resolveScenarioTitle(
                          record.scenarioId,
                          record.scenarioTitle,
                          allScenarios
                        )}
                        dateLabel={formatJournalDate(
                          record.updatedAt || record.createdAt,
                          lang
                        )}
                        meta={`${t('coachTurns', {
                          count: record.summary.stats.turns,
                        })} · ${record.summary.stats.corrections} ${t('coachCorrectionsInline')}`}
                        stamp={t('coachJournalStamp')}
                        onPress={() =>
                          router.push({
                            pathname: '/rehearse/summary',
                            params: { record: JSON.stringify(record) },
                          })
                        }
                      />
                    ))}
                  </ScrollView>
                )}
              </Reveal>

              <Reveal delay={180}>
                <SectionHeading
                  title={t('coachMyScenarios')}
                  colors={cozy}
                  action={
                    customScenarios.length > 0
                      ? `＋ ${t('coachNewScenario')}`
                      : undefined
                  }
                  onAction={() => router.push('/rehearse/editor')}
                  actionLabel={t('coachNewScenario')}
                  large={isLargeText}
                />
                {customScenarios.length > 0 ? (
                  <View
                    style={[
                      styles.listCard,
                      { backgroundColor: cozy.card, borderColor: cozy.cardBorder },
                    ]}
                  >
                    {customScenarios.map((scenario, index) => (
                      <View
                        key={scenario.id}
                        style={
                          index > 0
                            ? [styles.listDivider, { borderTopColor: cozy.line }]
                            : null
                        }
                      >
                        <ScenarioRow
                          icon="file"
                          tint={getCategoryTint('pitch', cozy)}
                          title={scenario.title}
                          subtitle={scenario.description}
                          meta={`${scenario.persona.accent ?? scenario.language} · ${t('coachTurns', {
                            count: scenario.max_turns,
                          })}`}
                          badge={t('coachMine')}
                          colors={cozy}
                          onPress={() => start(scenario)}
                          right={
                            <>
                              <RowIconButton
                                testID={`coach-edit-${scenario.id}`}
                                icon="edit"
                                label={`${t('coachEditScenario')}: ${scenario.title}`}
                                colors={cozy}
                                onPress={() => editScenario(scenario.id)}
                              />
                              <RowIconButton
                                testID={`coach-delete-${scenario.id}`}
                                icon="trash"
                                label={`${t('coachDeleteScenario')}: ${scenario.title}`}
                                colors={cozy}
                                onPress={() => void removeCustomScenario(scenario)}
                              />
                            </>
                          }
                        />
                      </View>
                    ))}
                  </View>
                ) : (
                  <MotionPressable
                    accessibilityRole="button"
                    accessibilityLabel={t('coachNewScenario')}
                    onPress={() => router.push('/rehearse/editor')}
                    style={[
                      styles.emptyCustomCard,
                      { backgroundColor: cozy.card, borderColor: cozy.cardBorder },
                    ]}
                    scaleTo={0.985}
                  >
                    <View
                      style={[
                        styles.emptyCustomIcon,
                        { backgroundColor: cozy.accentSoft },
                      ]}
                    >
                      <CoachGlyph name="plus" color={cozy.accentDeep} size={20} />
                    </View>
                    <View style={styles.emptyCustomBody}>
                      <Text style={[styles.emptyCustomTitle, { color: cozy.ink }]}>
                        {t('coachNewScenario')}
                      </Text>
                      <Text
                        style={[styles.emptyCustomDesc, { color: cozy.inkMuted }]}
                      >
                        {t('coachNoCustomScenarios')}
                      </Text>
                    </View>
                    <CoachGlyph name="arrowRight" color={cozy.accentDeep} size={16} />
                  </MotionPressable>
                )}
              </Reveal>
            </View>
          </ScrollView>

          <HomeBottomFade color={cozy.paper} />

          {compactHeader ? (
            <View
              pointerEvents="none"
              accessibilityElementsHidden
              importantForAccessibility="no-hide-descendants"
              style={styles.compactHeaderOuter}
            >
              <View
                style={[
                  styles.compactHeader,
                  {
                    backgroundColor: cozy.card,
                    borderColor: cozy.tabBorder,
                    shadowColor: cozy.shadow,
                    shadowOpacity: cozy.tabShadowOpacity,
                  },
                ]}
              >
                <View style={styles.brandMini}>
                  <BrandMark colors={cozy} size={29} />
                  <Text style={[styles.brandMiniName, { color: cozy.ink }]}>
                    {t('coachPageTitle')}
                  </Text>
                </View>
                <QuotaPill quota={quota} colors={cozy} compact />
              </View>
            </View>
          ) : null}
        </>
      )}
    </SafeAreaView>
  );
}

const styles = StyleSheet.create({
  container: { flex: 1 },
  stateContent: {
    flex: 1,
    width: '100%',
    maxWidth: 520,
    alignSelf: 'center',
    paddingHorizontal: 16,
  },
  scroll: { flex: 1 },
  contentInner: {
    width: '100%',
    maxWidth: 520,
    alignSelf: 'center',
    paddingHorizontal: 16,
  },
  center: { flex: 1, alignItems: 'center', justifyContent: 'center' },

  homeHead: {
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
    gap: 10,
    paddingTop: 6,
    paddingBottom: 10,
    paddingHorizontal: 2,
  },
  homeHeadLarge: {
    flexDirection: 'column',
    alignItems: 'flex-start',
    gap: 8,
  },
  brand: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 10,
    flex: 1,
    minWidth: 0,
  },
  brandCopy: { flexShrink: 1, minWidth: 0 },
  brandName: {
    fontSize: 22,
    lineHeight: 25,
    fontWeight: '800',
    letterSpacing: 0.2,
  },
  brandSub: {
    marginTop: 2,
    fontSize: 10,
    lineHeight: 14,
    fontWeight: '700',
  },

  notice: {
    borderWidth: 1,
    borderRadius: 16,
    padding: 14,
    marginBottom: 12,
  },
  noticeHead: { flexDirection: 'row', alignItems: 'center', gap: 7 },
  noticeTitle: { flex: 1, fontSize: 13, lineHeight: 19, fontWeight: '700' },
  noticeDesc: { marginTop: 6, fontSize: 12, lineHeight: 18, fontWeight: '500' },

  heroShadow: {
    borderRadius: 30,
    shadowRadius: 18,
    shadowOffset: { width: 0, height: 10 },
    elevation: 5,
  },
  heroCard: {
    borderRadius: 30,
    borderWidth: 1,
    overflow: 'hidden',
  },
  heroArt: {
    width: '100%',
    aspectRatio: 2,
    overflow: 'hidden',
  },
  heroBadge: {
    position: 'absolute',
    top: 12,
    left: 12,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 6,
    minHeight: 27,
    paddingVertical: 4,
    paddingLeft: 9,
    paddingRight: 11,
    borderRadius: 999,
    borderWidth: 1,
    zIndex: 3,
    shadowColor: '#5C3C1C',
    shadowOpacity: 0.16,
    shadowRadius: 8,
    shadowOffset: { width: 0, height: 4 },
    elevation: 4,
  },
  heroBadgeText: {
    fontSize: 10.5,
    lineHeight: 14,
    fontWeight: '800',
    letterSpacing: 0.2,
  },
  glassButton: {
    position: 'absolute',
    top: 12,
    right: 12,
    width: 29,
    height: 29,
    borderRadius: 15,
    borderWidth: 1,
    alignItems: 'center',
    justifyContent: 'center',
    zIndex: 3,
    shadowColor: '#5C3C1C',
    shadowOpacity: 0.14,
    shadowRadius: 8,
    shadowOffset: { width: 0, height: 4 },
    elevation: 4,
  },
  heroBody: {
    paddingTop: 11,
    paddingHorizontal: 16,
    paddingBottom: 14,
  },
  heroDesc: {
    marginTop: 5,
    fontSize: 12,
    lineHeight: 19,
    fontWeight: '500',
  },
  metaRow: {
    flexDirection: 'row',
    flexWrap: 'wrap',
    alignItems: 'center',
    gap: 6,
    marginTop: 9,
  },
  avatarMini: {
    width: 16,
    height: 16,
    borderRadius: 8,
    alignItems: 'center',
    justifyContent: 'center',
    marginLeft: -4,
    flexShrink: 0,
  },
  avatarMiniText: { fontSize: 8.5, lineHeight: 12, fontWeight: '800' },
  categoryDot: { width: 7, height: 7, borderRadius: 4 },
  routeBlock: { marginTop: 9 },
  routeLabels: {
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
    gap: 8,
    flexWrap: 'wrap',
  },
  routeCount: {
    fontSize: 10.5,
    lineHeight: 15,
    fontWeight: '700',
    fontVariant: ['tabular-nums'],
  },
  pendingPill: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 4,
    minHeight: 20,
    paddingVertical: 2,
    paddingHorizontal: 7,
    borderRadius: 999,
  },
  pendingDot: { width: 5, height: 5, borderRadius: 3 },
  pendingText: { fontSize: 9, lineHeight: 12, fontWeight: '800' },
  perforation: {
    position: 'relative',
    marginTop: 11,
    marginBottom: 9,
    marginHorizontal: -16,
    height: 14,
    justifyContent: 'center',
  },
  perfLine: {
    position: 'absolute',
    left: 0,
    right: 0,
    top: 6,
  },
  notch: {
    position: 'absolute',
    top: -0.5,
    width: 15,
    height: 15,
    borderRadius: 7.5,
    zIndex: 2,
  },
  notchLeft: { left: -7.5 },
  notchRight: { right: -7.5 },
  heroCta: {
    minHeight: 47,
    borderRadius: 999,
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'center',
    gap: 8,
    paddingVertical: 12,
    paddingHorizontal: 18,
    shadowColor: '#111',
    shadowOpacity: 0.18,
    shadowRadius: 10,
    shadowOffset: { width: 0, height: 6 },
    elevation: 4,
  },
  heroCtaText: {
    fontSize: 14,
    lineHeight: 19,
    fontWeight: '800',
    letterSpacing: 0.2,
  },

  modeRow: {
    flexDirection: 'row',
    alignItems: 'stretch',
    gap: 8,
  },
  modeRowLarge: { flexDirection: 'column' },
  chipRow: { gap: 6, paddingRight: 4, paddingBottom: 1 },
  categoryChip: {
    minHeight: 28,
    paddingVertical: 5,
    paddingHorizontal: 11,
    borderRadius: 999,
    borderWidth: 1,
    alignItems: 'center',
    justifyContent: 'center',
  },
  categoryChipText: {
    fontSize: 10.5,
    lineHeight: 14,
    fontWeight: '700',
  },
  listCard: {
    marginTop: 10,
    borderRadius: 24,
    borderWidth: 1,
    overflow: 'hidden',
  },
  listDivider: { borderTopWidth: StyleSheet.hairlineWidth },

  journalEmpty: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 10,
    borderRadius: 23,
    borderWidth: 1,
    padding: 12,
  },
  journalEmptyIcon: {
    width: 34,
    height: 34,
    borderRadius: 13,
    alignItems: 'center',
    justifyContent: 'center',
    flexShrink: 0,
  },
  journalEmptyCopy: { flex: 1, minWidth: 0 },
  journalEmptyTitle: { fontSize: 12.5, lineHeight: 17, fontWeight: '800' },
  journalEmptyHint: {
    marginTop: 2,
    fontSize: 10.5,
    lineHeight: 15,
    fontWeight: '500',
  },
  journalRow: { gap: 9, paddingRight: 4, paddingBottom: 2 },

  emptyCustomCard: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 11,
    borderRadius: 23,
    borderWidth: 1,
    padding: 14,
  },
  emptyCustomIcon: {
    width: 36,
    height: 36,
    borderRadius: 13,
    alignItems: 'center',
    justifyContent: 'center',
    flexShrink: 0,
  },
  emptyCustomBody: { flex: 1, minWidth: 0 },
  emptyCustomTitle: { fontSize: 13, lineHeight: 18, fontWeight: '800' },
  emptyCustomDesc: {
    marginTop: 3,
    fontSize: 10.5,
    lineHeight: 15,
    fontWeight: '500',
  },

  compactHeaderOuter: {
    position: 'absolute',
    top: 4,
    left: 0,
    right: 0,
    alignItems: 'center',
    paddingHorizontal: 16,
    zIndex: 10,
  },
  compactHeader: {
    width: '100%',
    maxWidth: 488,
    minHeight: 46,
    borderRadius: 999,
    borderWidth: 1,
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
    paddingLeft: 9,
    paddingRight: 8,
    paddingVertical: 6,
    shadowRadius: 14,
    shadowOffset: { width: 0, height: 6 },
    elevation: 6,
  },
  brandMini: { flexDirection: 'row', alignItems: 'center', gap: 8 },
  brandMiniName: {
    fontSize: 15.5,
    lineHeight: 20,
    fontWeight: '800',
    letterSpacing: 0.2,
  },
});
