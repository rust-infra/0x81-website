import { useFocusEffect, useRouter } from 'expo-router';
import { useCallback, useState } from 'react';
import { ScrollView, StyleSheet, Text, View } from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import { Reveal } from '../../../components/Reveal';
import { MaterialSourceSheet, type MaterialSource } from '../../../components/rehearse/MaterialSourceSheet';
import {
  CoachGlyph,
  CoachGroup,
  CoachHeader,
  CoachRow,
  PrimaryButton,
  SectionLabel,
} from '../../../components/rehearse/CoachUi';
import { listCoachScenarios } from '../../../lib/rehearse-api-runtime';
import { loadInterviewProfiles } from '../../../lib/rehearse-storage';
import type { CoachScenario, InterviewProfileRecord } from '../../../lib/rehearse-types';
import { useI18n } from '../../../lib/i18n';
import { getHomeColors } from '../../../lib/cozy-theme';
import { useTheme } from '../../../lib/theme-context';

const INTERVIEW_IDS = [
  'interview_behavioral',
  'interview_screening',
  'interview_technical',
];

export default function InterviewEntryScreen() {
  const router = useRouter();
  const { t, lang } = useI18n();
  const { theme } = useTheme();
  const c = theme.colors;
  const cozy = getHomeColors(theme.name);
  const [interviewers, setInterviewers] = useState<CoachScenario[]>([]);
  const [profiles, setProfiles] = useState<InterviewProfileRecord[]>([]);
  const [selected, setSelected] = useState('interview_behavioral');
  const [sourceKind, setSourceKind] = useState<'resume' | 'job' | null>(null);

  useFocusEffect(
    useCallback(() => {
      void Promise.all([
        listCoachScenarios(lang).catch(() => []),
        loadInterviewProfiles(),
      ]).then(([scenarios, saved]) => {
        setInterviewers(scenarios.filter((scenario) => INTERVIEW_IDS.includes(scenario.id)));
        setProfiles(saved);
      });
    }, [lang])
  );

  const resume = profiles.find((profile) => profile.kind === 'resume');
  const job = profiles.find((profile) => profile.kind === 'job');

  const openMaterials = (kind: 'resume' | 'job', source?: MaterialSource) => {
    router.push({
      pathname: '/rehearse/material/materials',
      params: { kind, interviewerId: selected, source },
    });
  };

  const start = () => {
    if (!resume) {
      setSourceKind('resume');
      return;
    }
    const profile =
      job?.profile
        ? `[RESUME PROFILE]\n${resume.profile}\n\n[JOB PROFILE]\n${job.profile}`
        : resume.profile;
    router.push({
      pathname: '/rehearse/session',
      params: {
        scenarioId: selected,
        source: 'preset',
        interviewKind: job ? 'resume_job' : 'resume',
        profile,
      },
    });
  };

  return (
    <SafeAreaView style={[styles.container, { backgroundColor: c.paper }]} edges={['top', 'bottom']}>
      <CoachHeader title={t('coachInterviewTitle')} onBack={() => router.back()} />
      <ScrollView style={styles.scroll} contentContainerStyle={styles.body} showsVerticalScrollIndicator={false}>
        <Reveal>
          <View
            style={[
              styles.intro,
              { backgroundColor: cozy.amberSoft, borderColor: cozy.noticeBorder, borderWidth: 1 },
            ]}
          >
          <View style={styles.introTitleRow}>
            <CoachGlyph name="spark" color={cozy.amberDeep} size={14} />
            <Text style={[styles.introTitle, { color: cozy.amberDeep }]}>{t('coachInterviewIntro')}</Text>
          </View>
          <Text style={[styles.introText, { color: c.inkLight }]}>{t('coachReminder')}</Text>
          </View>
        </Reveal>

        <Reveal delay={60}>
          <SectionLabel>{t('coachChooseInterviewer')}</SectionLabel>
          <CoachGroup>
          {interviewers.map((interviewer) => {
            const isSelected = selected === interviewer.id;
            return (
              <CoachRow
                key={interviewer.id}
                icon="person"
                tone="sky"
                selected={isSelected}
                title={interviewer.title}
                subtitle={interviewer.description}
                meta={`${interviewer.persona.name} · ${interviewer.persona.accent ?? interviewer.language}`}
                badge={isSelected ? t('coachSelected') : undefined}
                onPress={() => setSelected(interviewer.id)}
              />
            );
          })}
          </CoachGroup>
        </Reveal>

        <Reveal delay={120}>
          <SectionLabel>{t('coachMaterials')}</SectionLabel>
          <CoachGroup>
          <CoachRow
            icon="file"
            tone="sky"
            title={resume ? t('coachMyResume') : t('coachAddResume')}
            subtitle={resume ? t('coachProfileTitle') : t('coachPasteText')}
            meta={resume ? t('coachProfileChars', { count: resume.profile.length }) : undefined}
            onPress={() => setSourceKind('resume')}
          />
          <CoachRow
            icon="plus"
            tone="sky"
            title={job ? t('coachJob') : t('coachAddJob')}
            subtitle={job ? t('coachChars', { count: job.profile.length }) : t('coachPasteText')}
            dashed={!job}
            onPress={() => setSourceKind('job')}
          />
          </CoachGroup>
          <Text style={[styles.help, { color: c.inkMuted }]}>
            {t('coachMaterialHint')} {t('coachMaterialLocalOnly')}
          </Text>
        </Reveal>

      </ScrollView>
      <View style={styles.sticky}>
        <PrimaryButton label={t('coachStartInterview')} onPress={start} />
      </View>
      <MaterialSourceSheet
        visible={!!sourceKind}
        title={sourceKind === 'job' ? t('coachAddJob') : t('coachAddResume')}
        onCancel={() => setSourceKind(null)}
        onSelect={(source) => {
          const kind = sourceKind ?? 'resume';
          setSourceKind(null);
          openMaterials(kind, source);
        }}
      />
    </SafeAreaView>
  );
}

const styles = StyleSheet.create({
  container: { flex: 1 },
  scroll: { flex: 1 },
  body: { paddingHorizontal: 16, paddingBottom: 24 },
  intro: { borderRadius: 16, padding: 11 },
  introTitleRow: { flexDirection: 'row', alignItems: 'center', gap: 6 },
  introTitle: { flex: 1, fontSize: 12.5, fontWeight: '800', lineHeight: 18 },
  introText: { fontSize: 11, lineHeight: 16, marginTop: 4 },
  help: { fontSize: 10.5, lineHeight: 16, marginTop: 8, paddingHorizontal: 2 },
  sticky: { paddingHorizontal: 16, paddingTop: 8, paddingBottom: 10 },
});
