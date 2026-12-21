import { useLocalSearchParams, useRouter } from 'expo-router';
import { useEffect, useState } from 'react';
import { ScrollView, StyleSheet, Text, TextInput, View } from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import { MotionPressable } from '../../components/MotionPressable';
import { Reveal } from '../../components/Reveal';
import {
  CoachGlyph,
  CoachGroup,
  CoachHeader,
  CoachRow,
  PrimaryButton,
  SecondaryButton,
  SectionLabel,
} from '../../components/rehearse/CoachUi';
import { draftCoachScenario } from '../../lib/rehearse-api-runtime';
import {
  deleteCustomScenario,
  loadCustomScenarios,
  saveCustomScenario,
} from '../../lib/rehearse-storage';
import type {
  CoachCategory,
  CoachDifficulty,
  CoachLanguage,
  CoachScenario,
  CoachSetting,
  CoachTone,
} from '../../lib/rehearse-types';
import {
  normalizeCoachScenario,
  scenarioFromTemplate,
  type CoachScenarioErrors,
} from '../../lib/rehearse-validation';
import { useI18n } from '../../lib/i18n';
import { animateNextLayout, useReducedMotion } from '../../lib/motion';
import { getHomeColors } from '../../lib/cozy-theme';
import { useTheme } from '../../lib/theme-context';
import { confirmAsync, useToast } from '../../lib/toast';

function newScenario(): CoachScenario {
  return {
    id: `custom_${Date.now()}_${Math.random().toString(36).slice(2, 8)}`,
    source: 'custom',
    category: 'daily',
    language: 'en-US',
    title: '',
    description: '',
    persona: { name: 'Alex', role: 'Teammate', accent: null, tone: 'friendly' },
    setting: 'meeting',
    opening_line: '',
    focus_points: [],
    difficulty: 'core',
    max_turns: 8,
  };
}

export default function CoachEditorScreen() {
  const { scenarioId } = useLocalSearchParams<{ scenarioId?: string }>();
  const router = useRouter();
  const { t, lang } = useI18n();
  const { theme } = useTheme();
  const toast = useToast();
  const reduceMotion = useReducedMotion();
  const c = theme.colors;
  const cozy = getHomeColors(theme.name);
  const [scenario, setScenario] = useState<CoachScenario>(newScenario);
  const [description, setDescription] = useState('');
  const [focusText, setFocusText] = useState('');
  const [errors, setErrors] = useState<CoachScenarioErrors>({});
  const [busy, setBusy] = useState(false);
  const [draftGenerated, setDraftGenerated] = useState(false);

  useEffect(() => {
    if (!scenarioId) return;
    void loadCustomScenarios().then((items) => {
      const found = items.find((item) => item.id === scenarioId);
      if (!found) return;
      setScenario(found);
      setFocusText(found.focus_points.join(', '));
      setDraftGenerated(true);
    });
  }, [scenarioId]);

  const apply = (next: CoachScenario) => {
    setScenario(next);
    setFocusText(next.focus_points.join(', '));
    setErrors({});
  };

  const generate = async () => {
    if (!description.trim()) return;
    setBusy(true);
    try {
      const draft = await draftCoachScenario(description.trim(), lang);
      apply({ ...draft, id: scenario.id, source: 'custom' });
      animateNextLayout(reduceMotion);
      setDraftGenerated(true);
    } catch {
      toast(t('coachDraftFailed'));
    } finally {
      setBusy(false);
    }
  };

  const save = async () => {
    const focusPoints = focusText
      .split(/[,，、]/)
      .map((point) => point.trim())
      .filter(Boolean);
    const result = normalizeCoachScenario({ ...scenario, focus_points: focusPoints });
    if (!result.ok) {
      setErrors(result.errors);
      toast(t('coachValidationFailed'));
      return;
    }
    await saveCustomScenario(result.scenario);
    toast(t('saved'));
    router.replace('/(tabs)/rehearse');
  };

  const categoryOptions = [
    { value: 'interview', label: t('coachCategoryInterview') },
    { value: 'pitch', label: t('coachCategoryPitch') },
    { value: 'hard_talk', label: t('coachCategoryHardTalk') },
    { value: 'daily', label: t('coachCategoryDaily') },
  ];
  const toneOptions = [
    { value: 'friendly', label: t('coachToneFriendly') },
    { value: 'neutral', label: t('coachToneNeutral') },
    { value: 'direct', label: t('coachToneDirect') },
    { value: 'challenging', label: t('coachToneChallenging') },
  ];
  const settingOptions = [
    { value: 'meeting', label: t('coachSettingMeeting') },
    { value: 'one_on_one', label: t('coachSettingOneOnOne') },
    { value: 'coffee_chat', label: t('coachSettingCoffeeChat') },
    { value: 'phone_call', label: t('coachSettingPhoneCall') },
  ];
  const difficultyOptions = [
    { value: 'easy', label: t('coachDifficultyEasy') },
    { value: 'core', label: t('coachDifficultyCore') },
    { value: 'challenge', label: t('coachDifficultyChallenge') },
  ];

  const remove = async () => {
    if (!scenarioId) return;
    const ok = await confirmAsync(t('coachDelete'), scenario.title);
    if (!ok) return;
    await deleteCustomScenario(scenarioId);
    toast(t('saved'));
    router.replace('/(tabs)/rehearse');
  };

  return (
    <SafeAreaView style={[styles.container, { backgroundColor: c.paper }]} edges={['top', 'bottom']}>
      <CoachHeader
        title={scenarioId ? t('coachEdit') : t('coachNewScenario')}
        onBack={() => router.back()}
        right={
          <MotionPressable onPress={() => void save()} hitSlop={12}>
            <Text style={{ color: cozy.accentDeep, fontWeight: '900', fontSize: 12.5 }}>
              {t('save')}
            </Text>
          </MotionPressable>
        }
      />

      <ScrollView style={styles.scroll} contentContainerStyle={styles.body} keyboardShouldPersistTaps="handled">
        <Reveal>
        <View
          style={[
            styles.draftCard,
            { backgroundColor: cozy.amberSoft, borderColor: cozy.noticeBorder, borderWidth: 1 },
          ]}
        >
          <View style={styles.draftTitleRow}>
            <CoachGlyph name="spark" color={cozy.amberDeep} size={13} />
            <Text style={[styles.draftTitle, { color: cozy.amberDeep }]}>
              {t('coachAiDraftTitle')}
            </Text>
          </View>
          <Text style={[styles.draftDesc, { color: c.inkLight }]}>{t('coachAiDraftDesc')}</Text>
          <TextInput
            style={[
              styles.input,
              styles.draftInput,
              { backgroundColor: c.card, color: c.ink, borderColor: c.border },
            ]}
            value={description}
            onChangeText={setDescription}
            placeholder={t('coachAiDraftPlaceholder')}
            placeholderTextColor={c.inkMuted}
            multiline
            maxLength={200}
          />
          <MotionPressable
            disabled={busy || !description.trim()}
            onPress={() => void generate()}
            style={[styles.draftButton, { backgroundColor: busy ? c.inkMuted : c.buttonBg }]}
          >
            <Text style={{ color: c.buttonText, fontWeight: '900', fontSize: 13 }}>
              {busy ? t('saving') : draftGenerated ? t('coachRegenerate') : t('coachGenerateDraft')}
            </Text>
          </MotionPressable>
          <Text style={[styles.hint, { color: c.inkMuted }]}>{t('coachPrivacyHint')}</Text>
        </View>
        </Reveal>

        <Reveal delay={50}>
          <SectionLabel>{t('coachFromTemplate')}</SectionLabel>
          <View style={styles.chips}>
          {['incident_sync', 'scope_deadline', 'cross_timezone_handoff', 'growth_1on1'].map((id) => {
            const template = scenarioFromTemplate(id, lang);
            if (!template) return null;
            return (
              <MotionPressable
                key={id}
                onPress={() => {
                  apply({ ...template, id: scenario.id });
                  animateNextLayout(reduceMotion);
                  setDraftGenerated(true);
                }}
                style={[styles.chip, { backgroundColor: c.card, borderColor: c.border }]}
              >
                <Text style={{ color: c.inkLight, fontSize: 11, fontWeight: '800' }}>
                  {template.title}
                </Text>
              </MotionPressable>
            );
          })}
          </View>
        </Reveal>

        {draftGenerated ? (
          <Reveal delay={70}>
            <SectionLabel>{t('coachGeneratedFields')}</SectionLabel>
            <CoachGroup>
              <CoachRow
                title={t('coachPersonaSummary')}
                subtitle={`${scenario.persona.name} · ${scenario.persona.role}`}
                meta={`${scenario.persona.accent ?? scenario.language} · ${toneOptions.find((item) => item.value === scenario.persona.tone)?.label ?? scenario.persona.tone}`}
              />
              <CoachRow
                title={t('coachOpeningLine')}
                subtitle={scenario.opening_line || t('coachPasteText')}
                meta={scenario.opening_line ? t('coachKept') : undefined}
              />
              <CoachRow
                title={t('coachFocusPoints')}
                subtitle={focusText || '—'}
                meta={t('coachItems', {
                  count: focusText.split(/[,，、]/).filter((item) => item.trim()).length,
                })}
              />
              <CoachRow
                title={`${t('coachDifficulty')} / ${t('coachMaxTurns')}`}
                subtitle={`${t(
                  scenario.difficulty === 'easy'
                    ? 'coachDifficultyEasy'
                    : scenario.difficulty === 'challenge'
                      ? 'coachDifficultyChallenge'
                      : 'coachDifficultyCore'
                )} · ${t('coachTurns', { count: scenario.max_turns })}`}
              />
            </CoachGroup>
          </Reveal>
        ) : null}

        <SectionLabel>{t('coachManualEntry')}</SectionLabel>
        <Field
          label={t('coachTitle')}
          value={scenario.title}
          onChange={(value) => apply({ ...scenario, title: value })}
          invalid={!!errors.title}
          maxLength={80}
        />
        <Field
          label={t('coachDescription')}
          value={scenario.description}
          onChange={(value) => apply({ ...scenario, description: value })}
          invalid={!!errors.description}
          multiline
          maxLength={220}
        />
        <Text style={[styles.fieldLabel, { color: c.inkMuted }]}>{t('coachPersonaLabel')}</Text>
        <View style={styles.twoColumns}>
          <Field
            style={styles.twoColumnField}
            hideLabel
            label={t('coachPersonaName')}
            value={scenario.persona.name}
            onChange={(value) => apply({ ...scenario, persona: { ...scenario.persona, name: value } })}
            invalid={!!errors.name}
            maxLength={40}
          />
          <Field
            style={styles.twoColumnField}
            hideLabel
            label={t('coachPersonaRole')}
            value={scenario.persona.role}
            onChange={(value) => apply({ ...scenario, persona: { ...scenario.persona, role: value } })}
            invalid={!!errors.role}
            maxLength={80}
          />
        </View>
        <Field
          label={t('coachOpeningLine')}
          value={scenario.opening_line}
          onChange={(value) =>
            // 英文改了就丢掉旧的中文对照与推荐语 —— 它们是为原来那句生成的，
            // 留着会显示出对不上的翻译和建议。
            apply({
              ...scenario,
              opening_line: value,
              opening_line_translation: undefined,
              opening_next_lines: undefined,
            })
          }
          invalid={!!errors.opening_line}
          multiline
          maxLength={220}
        />
        <Field
          label={t('coachFocusPoints')}
          value={focusText}
          onChange={setFocusText}
          invalid={!!errors.focus_points}
          multiline
        />

        <View style={[styles.propsCard, { backgroundColor: c.card, borderColor: c.border }]}>
          <Selector
            first
            label={t('coachCategory')}
            options={categoryOptions}
            selected={scenario.category}
            onSelect={(value) => apply({ ...scenario, category: value as CoachCategory })}
          />
          <Selector
            label={t('coachLanguage')}
            options={['en-US', 'en-GB', 'en-IN', 'en-AU', 'zh-CN'].map((value) => ({ value, label: value }))}
            selected={scenario.language}
            onSelect={(value) => apply({ ...scenario, language: value as CoachLanguage })}
            hint={scenario.language === 'zh-CN' ? t('coachAccentHint') : undefined}
          />
          <Selector
            label={t('coachTone')}
            options={toneOptions}
            selected={scenario.persona.tone}
            onSelect={(value) =>
              apply({ ...scenario, persona: { ...scenario.persona, tone: value as CoachTone } })
            }
          />
          <Selector
            label={t('coachSetting')}
            options={settingOptions}
            selected={scenario.setting}
            onSelect={(value) => apply({ ...scenario, setting: value as CoachSetting })}
          />
          <Selector
            label={t('coachDifficulty')}
            options={difficultyOptions}
            selected={scenario.difficulty}
            onSelect={(value) => apply({ ...scenario, difficulty: value as CoachDifficulty })}
          />
          <View style={[styles.turnsRow, { borderTopColor: c.divider }]}>
            <Text style={[styles.selectorLabel, { color: c.ink }]}>{t('coachMaxTurns')}</Text>
            <TextInput
              value={String(scenario.max_turns)}
              onChangeText={(value) => apply({ ...scenario, max_turns: Number(value) || 3 })}
              keyboardType="number-pad"
              style={[
                styles.turnsInput,
                { backgroundColor: c.inputBg, color: c.ink, borderColor: c.border },
              ]}
            />
          </View>
        </View>
      </ScrollView>
      <View style={styles.sticky}>
        <PrimaryButton label={t('coachSaveScenario')} onPress={() => void save()} />
        {scenarioId ? (
          <View style={{ marginTop: 8 }}>
            <SecondaryButton label={t('coachDelete')} onPress={() => void remove()} />
          </View>
        ) : null}
      </View>
    </SafeAreaView>
  );
}

function Field({
  label,
  value,
  onChange,
  invalid,
  multiline,
  maxLength,
  keyboardType,
  style,
  hideLabel,
}: {
  label: string;
  value: string;
  onChange: (value: string) => void;
  invalid?: boolean;
  multiline?: boolean;
  maxLength?: number;
  keyboardType?: 'default' | 'number-pad';
  style?: object;
  hideLabel?: boolean;
}) {
  const { theme } = useTheme();
  const c = theme.colors;
  return (
    <View style={[styles.field, style]}>
      {hideLabel ? null : (
        <Text style={[styles.fieldLabel, { color: c.inkMuted }]}>{label}</Text>
      )}
      <TextInput
        value={value}
        onChangeText={onChange}
        multiline={multiline}
        maxLength={maxLength}
        keyboardType={keyboardType}
        style={[
          styles.input,
          multiline && styles.multiline,
          {
            backgroundColor: c.inputBg,
            color: c.ink,
            borderColor: invalid ? c.accent : c.border,
          },
        ]}
      />
    </View>
  );
}

function Selector({
  label,
  options,
  selected,
  onSelect,
  hint,
  first,
}: {
  label: string;
  options: Array<{ value: string; label: string }>;
  selected: string;
  onSelect: (value: string) => void;
  hint?: string;
  first?: boolean;
}) {
  const { theme } = useTheme();
  const c = theme.colors;
  return (
    <View
      style={[
        styles.selectorRow,
        first ? null : { borderTopWidth: StyleSheet.hairlineWidth, borderTopColor: c.divider },
      ]}
    >
      <Text style={[styles.selectorLabel, { color: c.ink }]}>{label}</Text>
      <View style={styles.chips}>
        {options.map((option) => {
          const active = option.value === selected;
          return (
            <MotionPressable
              key={option.value}
              onPress={() => onSelect(option.value)}
              style={[
                styles.chip,
                {
                  backgroundColor: active ? c.buttonBg : c.card,
                  borderColor: active ? c.buttonBg : c.border,
                },
              ]}
            >
              <Text
                style={{
                  color: active ? c.buttonText : c.inkLight,
                  fontSize: 11,
                  fontWeight: '800',
                }}
              >
                {option.label}
              </Text>
            </MotionPressable>
          );
        })}
      </View>
      {hint ? (
        <Text style={[styles.selectorHint, { color: c.inkMuted }]}>{hint}</Text>
      ) : null}
    </View>
  );
}

const styles = StyleSheet.create({
  container: { flex: 1 },
  scroll: { flex: 1 },
  body: { paddingHorizontal: 16, paddingBottom: 24 },
  draftCard: { borderRadius: 18, padding: 11 },
  draftTitleRow: { flexDirection: 'row', alignItems: 'center', gap: 6 },
  draftTitle: { fontSize: 12.5, fontWeight: '900' },
  draftDesc: { fontSize: 10.5, lineHeight: 16, marginTop: 3 },
  input: {
    borderWidth: 1,
    borderRadius: 12,
    paddingHorizontal: 10,
    paddingVertical: 8,
    fontSize: 12.5,
  },
  draftInput: { minHeight: 56, textAlignVertical: 'top', marginTop: 8, fontSize: 12 },
  draftButton: {
    alignItems: 'center',
    borderRadius: 999,
    paddingVertical: 10,
    marginTop: 8,
  },
  hint: { fontSize: 10, lineHeight: 15, marginTop: 7 },
  field: { marginTop: 11 },
  fieldLabel: { fontSize: 10.5, fontWeight: '800', marginBottom: 4, marginLeft: 1 },
  multiline: { minHeight: 64, textAlignVertical: 'top' },
  twoColumns: { flexDirection: 'row', gap: 8 },
  twoColumnField: { flex: 1 },
  chips: { flexDirection: 'row', flexWrap: 'wrap', gap: 5 },
  chip: { borderWidth: 1, borderRadius: 999, paddingHorizontal: 10, paddingVertical: 5 },
  propsCard: { borderWidth: 1, borderRadius: 20, paddingHorizontal: 12, marginTop: 14 },
  selectorRow: { paddingVertical: 10 },
  selectorLabel: { fontSize: 12.5, fontWeight: '800', marginBottom: 6 },
  selectorHint: { fontSize: 9.5, lineHeight: 14, marginTop: 4 },
  turnsRow: {
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
    paddingVertical: 10,
    borderTopWidth: StyleSheet.hairlineWidth,
  },
  turnsInput: {
    width: 64,
    borderWidth: 1,
    borderRadius: 10,
    paddingHorizontal: 8,
    paddingVertical: 5,
    textAlign: 'center',
    fontSize: 12.5,
    fontWeight: '800',
  },
  sticky: { paddingHorizontal: 16, paddingTop: 10, paddingBottom: 10 },
});
