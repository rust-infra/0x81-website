import { useFocusEffect, useRouter } from 'expo-router';
import { useCallback, useEffect, useRef, useState } from 'react';
import { Animated, Easing, ScrollView, StyleSheet, Text, View } from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import { MotionPressable } from '../../components/MotionPressable';
import { Reveal } from '../../components/Reveal';
import Segmented from '../../components/Segmented';
import { CoachGlyph, CoachHeader } from '../../components/rehearse/CoachUi';
import { ENGLISH_LESSONS } from '../../lib/english-learning-data';
import { getCoachQuota } from '../../lib/rehearse-api-runtime';
import { canStartCoach } from '../../lib/rehearse-selection';
import type { CoachQuotaStatus, CoachScenario } from '../../lib/rehearse-types';
import { useI18n } from '../../lib/i18n';
import { animateNextLayout, useReducedMotion } from '../../lib/motion';
import { getHomeColors } from '../../lib/cozy-theme';
import { useTheme } from '../../lib/theme-context';
import { useToast } from '../../lib/toast';

type Deck = '第一册' | '第二册';

export default function EnglishLearningScreen() {
  const router = useRouter();
  const { t } = useI18n();
  const { theme } = useTheme();
  const toast = useToast();
  const reduceMotion = useReducedMotion();
  const c = theme.colors;
  const cozy = getHomeColors(theme.name);

  const goBack = () => {
    if (router.canGoBack()) router.back();
    else router.replace('/(tabs)/rehearse');
  };
  const [deck, setDeck] = useState<Deck>('第一册');
  const [expanded, setExpanded] = useState<Record<string, boolean>>({});
  const [quota, setQuota] = useState<CoachQuotaStatus | null>(null);

  useFocusEffect(
    useCallback(() => {
      getCoachQuota()
        .then(setQuota)
        .catch(() => setQuota(null));
    }, [])
  );

  const start = (scenario: CoachScenario) => {
    if (quota) {
      const check = canStartCoach({ quota, scenario });
      if (!check.ok) {
        toast(t(check.reason === 'llm' ? 'coachUnavailableLLM' : 'coachQuotaTitle'));
        return;
      }
    }
    router.push({
      pathname: '/rehearse/session',
      params: { scenarioId: scenario.id, source: 'custom' },
    });
  };

  const lessons = ENGLISH_LESSONS.filter((lesson) => lesson.deck === deck);
  const main = lessons.filter((lesson) => lesson.track === 'main');
  const tech = lessons.filter((lesson) => lesson.track === 'tech');
  const deckOptions = [
    { key: '第一册' as const, label: t('englishDeck1') },
    { key: '第二册' as const, label: t('englishDeck2') },
  ];

  const renderLesson = (lesson: (typeof lessons)[number], index: number) => {
    const open = !!expanded[lesson.id];
    return (
      <Reveal key={lesson.id} delay={index * 45}>
        <View
          style={[
            styles.card,
            {
              backgroundColor: c.card,
              borderColor: c.border,
            },
          ]}
        >
        <MotionPressable
          accessibilityRole="button"
          onPress={() => {
            animateNextLayout(reduceMotion);
            setExpanded((prev) => ({ ...prev, [lesson.id]: !prev[lesson.id] }));
          }}
          style={styles.lessonHead}
        >
          <View style={styles.lessonTitleBlock}>
            <Text style={[styles.lessonNumber, { color: c.inkMuted }]}>Lesson {lesson.number}</Text>
            <Text style={[styles.lessonTitle, { color: c.ink }]}>{lesson.title}</Text>
            {lesson.chinese ? (
              <Text style={[styles.lessonChinese, { color: c.inkMuted }]}>{lesson.chinese}</Text>
            ) : null}
          </View>
          <View style={styles.lessonMeta}>
            <Text style={[styles.metaText, { color: c.inkMuted }]}>
              {t('englishDialogueCount', { count: lesson.dialogues.length })}
            </Text>
            <LessonChevron open={open} color={c.inkMuted} />
          </View>
        </MotionPressable>
        {open ? (
          <View style={[styles.dialogueList, { borderTopColor: c.divider }]}>
            {lesson.dialogues.map((dialogue) => (
              <MotionPressable
                key={dialogue.id}
                accessibilityRole="button"
                onPress={() => start(dialogue.scenario)}
                style={[styles.dialogueRow, { backgroundColor: c.inputBg }]}
              >
                <View style={[styles.dialogueIcon, { backgroundColor: cozy.skySoft }]}>
                  <CoachGlyph name="chat" color={cozy.skyDeep} size={12} />
                </View>
                <Text style={[styles.dialogueText, { color: c.ink }]}>{dialogue.title}</Text>
                <CoachGlyph name="arrowRight" color={c.inkMuted} size={14} />
              </MotionPressable>
            ))}
          </View>
        ) : null}
        </View>
      </Reveal>
    );
  };

  return (
    <SafeAreaView style={[styles.screen, { backgroundColor: c.paper }]} edges={['top', 'bottom']}>
      <CoachHeader title={t('englishLearningTitle')} onBack={goBack} />
      <View style={styles.deckRow}>
        <Segmented
          options={deckOptions}
          value={deck}
          onChange={(next) => {
            if (next === deck) return;
            animateNextLayout(reduceMotion);
            setDeck(next);
          }}
          style={styles.deckSegmented}
        />
      </View>
      <ScrollView contentContainerStyle={styles.body} showsVerticalScrollIndicator={false}>
        {main.map((lesson, index) => renderLesson(lesson, index))}
        {tech.length ? (
          <>
            <Text style={[styles.sectionLabel, { color: c.inkMuted }]}>{t('englishTech')}</Text>
            {tech.map((lesson, index) => renderLesson(lesson, main.length + index))}
          </>
        ) : null}
      </ScrollView>
    </SafeAreaView>
  );
}

function LessonChevron({ open, color }: { open: boolean; color: string }) {
  const reduceMotion = useReducedMotion();
  const progress = useRef(new Animated.Value(open ? 1 : 0)).current;
  useEffect(() => {
    Animated.timing(progress, {
      toValue: open ? 1 : 0,
      duration: reduceMotion ? 0 : 180,
      easing: Easing.out(Easing.cubic),
      useNativeDriver: true,
    }).start();
  }, [open, progress, reduceMotion]);
  return (
    <Animated.View
      style={{
        transform: [
          {
            rotate: progress.interpolate({
              inputRange: [0, 1],
              outputRange: ['0deg', '180deg'],
            }),
          },
        ],
      }}
    >
      <CoachGlyph name="chevronDown" color={color} size={15} />
    </Animated.View>
  );
}

const styles = StyleSheet.create({
  screen: { flex: 1 },
  deckRow: { paddingHorizontal: 16, paddingBottom: 10 },
  deckSegmented: {},
  body: { paddingHorizontal: 16, paddingBottom: 32, gap: 8 },
  sectionLabel: {
    fontSize: 11.5,
    fontWeight: '900',
    marginTop: 12,
    marginBottom: 2,
    paddingHorizontal: 4,
  },
  card: { borderWidth: 1, borderRadius: 18, overflow: 'hidden' },
  lessonHead: {
    flexDirection: 'row',
    alignItems: 'center',
    paddingHorizontal: 12,
    paddingVertical: 11,
    gap: 10,
  },
  lessonTitleBlock: { flex: 1, gap: 2 },
  lessonNumber: { fontSize: 10, fontWeight: '700', letterSpacing: 0.4 },
  lessonTitle: { fontSize: 13.5, fontWeight: '900', lineHeight: 18 },
  lessonChinese: { fontSize: 10.5 },
  lessonMeta: { alignItems: 'flex-end', gap: 2 },
  metaText: { fontSize: 10, fontWeight: '700' },
  dialogueList: { borderTopWidth: 1, padding: 8, gap: 6 },
  dialogueRow: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 7,
    borderRadius: 10,
    paddingHorizontal: 8,
    paddingVertical: 7,
  },
  dialogueIcon: {
    width: 22,
    height: 22,
    borderRadius: 8,
    alignItems: 'center',
    justifyContent: 'center',
  },
  dialogueText: { flex: 1, fontSize: 11.5, lineHeight: 16, fontWeight: '600' },
});
