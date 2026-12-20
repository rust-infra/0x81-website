import { useEffect, useRef, useState } from 'react';
import { Animated, Easing, StyleSheet, Text, View } from 'react-native';
import { MotionPressable } from '../MotionPressable';
import type { CoachFeedback } from '../../lib/rehearse-types';
import { useI18n } from '../../lib/i18n';
import { animateNextLayout, useReducedMotion } from '../../lib/motion';
import { getHomeColors } from '../../lib/cozy-theme';
import { useTheme } from '../../lib/theme-context';
import { CoachGlyph } from './CoachUi';

/**
 * The feedback itself: corrections, the more natural phrasing, the note and the
 * speakable chips. This is what gets attached to the message it corrects, so it
 * sits next to the sentence it is about rather than in a panel of its own.
 */
export function FeedbackBody({
  feedback,
  onSpeak,
}: {
  feedback: CoachFeedback;
  onSpeak: (text: string) => void;
}) {
  const { theme } = useTheme();
  const c = theme.colors;
  const cozy = getHomeColors(theme.name);
  const first = feedback.corrections[0];
  const natural = feedback.better_phrasing?.natural;

  return (
    <View style={styles.body}>
      {first ? (
        <View>
          <Text style={[styles.old, { color: c.studyMuted }]}>{first.original}</Text>
          <Text style={[styles.new, { color: cozy.sageDeep }]}>{first.corrected}</Text>
          {first.explanation_zh ? (
            <Text style={[styles.note, { color: c.inkLight }]}>
              {first.explanation_zh}
            </Text>
          ) : null}
        </View>
      ) : null}

      {!first && natural ? (
        <MotionPressable onPress={() => onSpeak(natural)}>
          <Text style={[styles.new, { color: cozy.sageDeep }]}>{natural}</Text>
          {feedback.better_phrasing?.note_zh ? (
            <Text style={[styles.note, { color: c.inkLight }]}>
              {feedback.better_phrasing.note_zh}
            </Text>
          ) : null}
        </MotionPressable>
      ) : null}

      {feedback.corrections.length > 1 ? (
        <View style={styles.moreCorrections}>
          {feedback.corrections.slice(1).map((item) => (
            <Text
              key={`${item.original}-${item.corrected}`}
              style={[styles.note, { color: c.inkLight }]}
            >
              · {item.original} → {item.corrected}
            </Text>
          ))}
        </View>
      ) : null}

      {natural || feedback.expressions.length > 0 ? (
        <View style={styles.chips}>
          {natural ? (
            <MotionPressable
              onPress={() => onSpeak(natural)}
              style={[styles.chip, { backgroundColor: cozy.chipBg, borderColor: c.border, borderWidth: 1 }]}
            >
              <Text style={{ color: c.inkLight, fontSize: 10, fontWeight: '700' }}>{natural}</Text>
            </MotionPressable>
          ) : null}
          {feedback.expressions.slice(0, 2).map((expression) => (
            <MotionPressable
              key={expression.text}
              onPress={() => onSpeak(expression.text)}
              style={[styles.chip, { backgroundColor: cozy.chipBg, borderColor: c.border, borderWidth: 1 }]}
            >
              <Text style={{ color: c.inkLight, fontSize: 10, fontWeight: '700' }}>{expression.text}</Text>
            </MotionPressable>
          ))}
        </View>
      ) : null}
    </View>
  );
}

/** Header label shared by both placements; each wrapper owns the row. */
function FeedbackHeading() {
  const { t } = useI18n();
  const { theme } = useTheme();
  const cozy = getHomeColors(theme.name);
  return (
    <>
      <CoachGlyph name="check" color={cozy.sageDeep} size={12} />
      <Text style={[styles.headerText, { color: cozy.sageDeep }]}>
        {t('coachBetterPhrasing')}
      </Text>
    </>
  );
}

/** One-line summary shown while a feedback card is folded away. */
function FeedbackPreview({ feedback }: { feedback: CoachFeedback }) {
  const { theme } = useTheme();
  const preview =
    feedback.better_phrasing?.natural ?? feedback.corrections[0]?.corrected;
  if (!preview) return null;
  return (
    <Text numberOfLines={1} style={[styles.preview, { color: theme.colors.studyMuted }]}>
      {preview}
    </Text>
  );
}

/**
 * The feedback for one turn, rendered *inside* that turn's own bubble: a
 * hairline divider, then the foldable header and body. Keeping it in the bubble
 * gives the message a single width (no detached panel sticking out past a short
 * bubble) and leaves no doubt about which turn it belongs to. Expanded by
 * default — the point is to read it while scrolling back — and one tap folds it
 * down to a single line.
 */
export function InlineFeedback({
  feedback,
  onSpeak,
  defaultOpen = true,
}: {
  feedback: CoachFeedback;
  onSpeak: (text: string) => void;
  defaultOpen?: boolean;
}) {
  const { theme } = useTheme();
  const c = theme.colors;
  const reduceMotion = useReducedMotion();
  const [open, setOpen] = useState(defaultOpen);
  const chevron = useRef(new Animated.Value(defaultOpen ? 1 : 0)).current;

  useEffect(() => {
    setOpen(defaultOpen);
  }, [defaultOpen]);

  useEffect(() => {
    Animated.timing(chevron, {
      toValue: open ? 1 : 0,
      duration: reduceMotion ? 0 : 180,
      easing: Easing.out(Easing.cubic),
      useNativeDriver: true,
    }).start();
  }, [chevron, open, reduceMotion]);

  const toggle = () => {
    animateNextLayout(reduceMotion);
    setOpen((value) => !value);
  };
  const chevronRotation = chevron.interpolate({
    inputRange: [0, 1],
    outputRange: ['0deg', '180deg'],
  });

  return (
    <View style={[styles.section, { borderTopColor: c.border }]}>
      <MotionPressable
        accessibilityRole="button"
        accessibilityState={{ expanded: open }}
        hitSlop={8}
        style={styles.header}
        onPress={toggle}
      >
        <FeedbackHeading />
        <Animated.View
          style={[
            styles.chevronWrap,
            { transform: [{ rotate: chevronRotation }] },
          ]}
        >
          <CoachGlyph name="chevronDown" color={c.studyMuted} size={14} />
        </Animated.View>
      </MotionPressable>

      {!open ? <FeedbackPreview feedback={feedback} /> : null}

      {open ? <FeedbackBody feedback={feedback} onSpeak={onSpeak} /> : null}
    </View>
  );
}

const styles = StyleSheet.create({
  card: {
    borderWidth: 1,
    borderLeftWidth: 3,
    borderRadius: 16,
    padding: 15,
    marginTop: 10,
  },
  // 附加在气泡内部的反馈区：靠一条细分隔线区分，而不是再套一层卡片外框。
  section: { marginTop: 7, paddingTop: 7, borderTopWidth: StyleSheet.hairlineWidth },
  header: { flexDirection: 'row', alignItems: 'center', gap: 5 },
  chevronWrap: { marginLeft: 'auto' },
  headerText: { fontSize: 10, fontWeight: '900', letterSpacing: 0.6 },
  preview: { fontSize: 11, lineHeight: 16, marginTop: 6, paddingRight: 12 },
  body: { marginTop: 7, gap: 7 },
  old: { fontSize: 11, lineHeight: 17, textDecorationLine: 'line-through' },
  new: { fontSize: 12.5, lineHeight: 19, fontWeight: '800' },
  note: { fontSize: 10.5, lineHeight: 16, marginTop: 3 },
  moreCorrections: { gap: 3 },
  chips: { flexDirection: 'row', flexWrap: 'wrap', gap: 6, marginTop: 2 },
  chip: { borderRadius: 999, overflow: 'hidden', paddingHorizontal: 9, paddingVertical: 4 },
});
