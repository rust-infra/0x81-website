import { useFocusEffect, useRouter } from 'expo-router';
import { useCallback, useMemo, useState } from 'react';
import { ScrollView, StyleSheet, Text, View } from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import { MotionPressable } from '../../components/MotionPressable';
import { Reveal } from '../../components/Reveal';
import {
  CoachGroup,
  CoachHeader,
  CoachRow,
  CoachRowAction,
  SectionLabel,
} from '../../components/rehearse/CoachUi';
import { ENGLISH_SCENARIOS } from '../../lib/english-learning-data';
import { listCoachScenarios } from '../../lib/rehearse-api-runtime';
import { resolveScenarioTitle } from '../../lib/rehearse-history';
import {
  clearRehearseHistory,
  deleteRehearseHistory,
  loadCustomScenarios,
  loadRehearseHistory,
} from '../../lib/rehearse-storage';
import type { CoachHistoryRecord, CoachScenario } from '../../lib/rehearse-types';
import { useI18n } from '../../lib/i18n';
import { animateNextLayout, useReducedMotion } from '../../lib/motion';
import { useTheme } from '../../lib/theme-context';
import { confirmAsync, useToast } from '../../lib/toast';

type Filter = 'all' | 'coach' | 'interview';

export default function CoachHistoryScreen() {
  const router = useRouter();
  const { t, lang } = useI18n();
  const { theme } = useTheme();
  const toast = useToast();
  const reduceMotion = useReducedMotion();
  const c = theme.colors;
  const [records, setRecords] = useState<CoachHistoryRecord[]>([]);
  const [scenarios, setScenarios] = useState<CoachScenario[]>([]);
  const [filter, setFilter] = useState<Filter>('all');

  useFocusEffect(
    useCallback(() => {
      void Promise.all([
        loadRehearseHistory(),
        listCoachScenarios(lang).catch(() => []),
        loadCustomScenarios(),
      ]).then(([history, presets, custom]) => {
        setRecords(history);
        setScenarios([...presets, ...custom, ...ENGLISH_SCENARIOS]);
      });
    }, [lang])
  );

  const remove = async (record: CoachHistoryRecord) => {
    const title = resolveScenarioTitle(record.scenarioId, record.scenarioTitle, scenarios);
    const ok = await confirmAsync(t('coachDelete'), title);
    if (!ok) return;
    await deleteRehearseHistory(record.id);
    animateNextLayout(reduceMotion);
    setRecords((items) => items.filter((item) => item.id !== record.id));
    toast(t('coachRecordDeleted'));
  };

  const clearAll = async () => {
    if (records.length === 0) return;
    const ok = await confirmAsync(t('coachClearAllHistory'), t('coachClearAllConfirm'));
    if (!ok) return;
    await clearRehearseHistory();
    animateNextLayout(reduceMotion);
    setRecords([]);
    toast(t('coachHistoryCleared'));
  };

  const visible = useMemo(() => {
    return records.filter((record) => {
      const interview =
        !!record.summary.interview_feedback || record.scenarioId.startsWith('interview_');
      if (filter === 'coach') return !interview;
      if (filter === 'interview') return interview;
      return true;
    });
  }, [filter, records]);

  const thisWeek = visible.filter(
    (record) => Date.now() - new Date(record.createdAt).getTime() < 7 * 86400_000
  );
  const earlier = visible.filter((record) => !thisWeek.includes(record));

  return (
    <SafeAreaView style={[styles.container, { backgroundColor: c.paper }]} edges={['top', 'bottom']}>
      <CoachHeader
        title={t('coachHistoryPageTitle')}
        right={
          records.length > 0 ? (
            <MotionPressable
              testID="coach-history-clear-all"
              accessibilityRole="button"
              accessibilityLabel={t('coachClearAllHistory')}
              hitSlop={10}
              onPress={() => void clearAll()}
              style={styles.clearButton}
            >
              <Text style={[styles.clearText, { color: c.inkMuted }]}>
                {t('coachClearAllHistory')}
              </Text>
            </MotionPressable>
          ) : null
        }
      />
      <ScrollView contentContainerStyle={styles.body} showsVerticalScrollIndicator={false}>
        <Reveal>
          <View style={styles.filters}>
          {([
            ['all', t('coachFilterAll')],
            ['coach', t('coachFilterCoach')],
            ['interview', t('coachFilterInterview')],
          ] as Array<[Filter, string]>).map(([value, label]) => (
            <MotionPressable
              key={value}
              accessibilityRole="button"
              accessibilityState={{ selected: filter === value }}
              onPress={() => {
                if (value === filter) return;
                animateNextLayout(reduceMotion);
                setFilter(value);
              }}
              style={[
                styles.filter,
                {
                  backgroundColor: filter === value ? c.buttonBg : c.card,
                  borderColor: filter === value ? c.buttonBg : c.border,
                },
              ]}
            >
              <Text
                style={{
                  color: filter === value ? c.buttonText : c.inkLight,
                  fontSize: 12,
                  fontWeight: '800',
                }}
              >
                {label}
              </Text>
            </MotionPressable>
          ))}
          </View>
        </Reveal>

        {visible.length === 0 ? (
          <Reveal delay={60}>
            <View style={[styles.empty, { borderColor: c.border }]}>
              <Text style={{ color: c.inkLight, fontSize: 13.5, fontWeight: '800' }}>
                {t('coachNoHistory')}
              </Text>
              <Text style={{ color: c.inkMuted, fontSize: 11.5, marginTop: 6 }}>
                {t('coachStartHint')}
              </Text>
            </View>
          </Reveal>
        ) : (
          <>
            {thisWeek.length ? (
              <Reveal delay={60}>
                <SectionLabel
                  action={
                    <Text style={{ color: c.inkMuted, fontSize: 10.5, fontWeight: '800' }}>
                      {t('coachCountTimes', { count: thisWeek.length })}
                    </Text>
                  }
                >
                  {t('coachThisWeek')}
                </SectionLabel>
                <CoachGroup>
                  {thisWeek.map((record) => (
                    <HistoryRow
                      key={record.id}
                      record={record}
                      scenarios={scenarios}
                      lang={lang}
                      onOpen={router.push}
                      onDelete={remove}
                    />
                  ))}
                </CoachGroup>
              </Reveal>
            ) : null}
            {earlier.length ? (
              <Reveal delay={120}>
                <SectionLabel>{t('coachEarlier')}</SectionLabel>
                <CoachGroup>
                  {earlier.map((record) => (
                    <HistoryRow
                      key={record.id}
                      record={record}
                      scenarios={scenarios}
                      lang={lang}
                      onOpen={router.push}
                      onDelete={remove}
                    />
                  ))}
                </CoachGroup>
              </Reveal>
            ) : null}
            <Reveal delay={180}>
              <Text style={[styles.footer, { color: c.inkMuted }]}>
                {t('coachHistoryLocalOnly', { count: visible.length })}
              </Text>
            </Reveal>
          </>
        )}
      </ScrollView>
    </SafeAreaView>
  );
}

function HistoryRow({
  record,
  scenarios,
  lang,
  onOpen,
  onDelete,
}: {
  record: CoachHistoryRecord;
  scenarios: CoachScenario[];
  lang: 'zh-CN' | 'en';
  onOpen: (options: { pathname: string; params: { record: string } }) => void;
  onDelete: (record: CoachHistoryRecord) => void;
}) {
  const { t } = useI18n();
  const { theme } = useTheme();
  const c = theme.colors;
  const interview =
    !!record.summary.interview_feedback || record.scenarioId.startsWith('interview_');
  const date = new Date(record.createdAt);
  const day =
    date.toDateString() === new Date().toDateString()
      ? t('coachToday')
      : date.toLocaleDateString(lang, { weekday: 'short' });
  const duration = `${Math.floor(record.durationSeconds / 60)}:${String(
    record.durationSeconds % 60
  ).padStart(2, '0')}`;
  const title = resolveScenarioTitle(record.scenarioId, record.scenarioTitle, scenarios);
  return (
    <CoachRow
      plain
      icon={
        <View
          style={{
            width: 8,
            height: 8,
            borderRadius: 4,
            borderWidth: 1,
            borderColor: c.accent,
          }}
        />
      }
      title={title}
      subtitle={`${record.summary.stats.corrections} ${t('coachCorrectionsInline')} · ${duration}`}
      meta={`${day} · ${t('coachTurns', { count: record.summary.stats.turns })}`}
      badge={interview ? t('coachFilterInterview') : undefined}
      onPress={() => onOpen({ pathname: '/rehearse/summary', params: { record: JSON.stringify(record) } })}
      right={
        <CoachRowAction
          testID={`coach-history-delete-${record.id}`}
          icon="trash"
          label={`${t('coachDeleteRecord')}: ${title}`}
          onPress={() => void onDelete(record)}
        />
      }
    />
  );
}

const styles = StyleSheet.create({
  container: { flex: 1 },
  // 浮动 Tab 栏是绝对定位的（约 58 + safe-area + 14），留白小于它就会盖住最后一行。
  body: { paddingHorizontal: 20, paddingBottom: 150 },
  clearButton: { paddingVertical: 6, paddingHorizontal: 4 },
  clearText: { fontSize: 12.5, fontWeight: '800' },
  filters: { flexDirection: 'row', gap: 7, marginTop: 4 },
  filter: { borderWidth: 1, borderRadius: 999, paddingHorizontal: 12, paddingVertical: 5 },
  empty: {
    borderWidth: 1,
    borderStyle: 'dashed',
    borderRadius: 16,
    alignItems: 'center',
    paddingVertical: 32,
    marginTop: 16,
  },
  footer: { textAlign: 'center', fontSize: 11, marginTop: 18, fontVariant: ['tabular-nums'] },
});
