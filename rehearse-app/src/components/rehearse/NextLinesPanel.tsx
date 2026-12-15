import { useEffect, useRef, useState } from 'react';
import { Animated, Easing, StyleSheet, Text, View } from 'react-native';
import { MotionPressable } from '../MotionPressable';
import type { CoachExpression } from '../../lib/rehearse-types';
import { useI18n } from '../../lib/i18n';
import { animateNextLayout, useReducedMotion } from '../../lib/motion';
import { useTheme } from '../../lib/theme-context';
import { CoachGlyph } from './CoachUi';

/**
 * 一条教练回复的「接下来可以怎么说」。
 *
 * 推荐语是**跟这条回复一起生成**的，所以它一出现就是定稿：这里没有"生成中"
 * 状态 —— 早先那个跳动的 pending 提示只在推荐语晚于回复到达时才成立，
 * 现在只会让已经定稿的旧卡无谓地显示"正在思考…"（教练思考由聊天里的
 * typing 气泡负责表达）。
 *
 * `embedded` 用于把它并进教练回复气泡内部（同一张卡片，用一条分隔线区分），
 * 而不是自己再画一张卡 —— 两者本来就是同一条回复的两部分。
 *
 * `defaultOpen` 让「最新一条」默认展开，而旧卡只留一行折叠入口：
 * 过期的推荐语不该继续抢注意力，但点开还能回看当时给了什么。
 */
export function NextLinesPanel({
  lines,
  onSpeak,
  onUseLine,
  embedded = false,
  defaultOpen = true,
}: {
  lines: CoachExpression[];
  onSpeak: (text: string) => void;
  onUseLine?: (text: string) => void;
  embedded?: boolean;
  defaultOpen?: boolean;
}) {
  const { t } = useI18n();
  const { theme } = useTheme();
  const c = theme.colors;
  const reduceMotion = useReducedMotion();
  const [open, setOpen] = useState(defaultOpen);
  const chevron = useRef(new Animated.Value(defaultOpen ? 1 : 0)).current;
  const shown = lines.slice(0, 2);

  // 有新的回复出现时，这张卡从「最新」变成「旧卡」：跟着收起，
  // 免得每轮又留一张展开的大卡把聊天撑得很长。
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

  if (!shown.length) return null;

  const toggle = () => {
    animateNextLayout(reduceMotion);
    setOpen((value) => !value);
  };
  const chevronRotation = chevron.interpolate({
    inputRange: [0, 1],
    outputRange: ['0deg', '180deg'],
  });

  return (
    <View
      style={
        embedded
          ? [styles.embedded, { borderTopColor: c.border }]
          : [styles.card, { backgroundColor: c.studyCard, borderColor: c.border, borderLeftColor: c.accent }]
      }
    >
      <MotionPressable
        accessibilityRole="button"
        accessibilityState={{ expanded: open }}
        hitSlop={8}
        style={styles.header}
        onPress={toggle}
      >
        <CoachGlyph name="chat" color={c.accent} size={15} />
        <Text style={[styles.headerText, { color: c.accent }]}>{t('coachNextLines')}</Text>
        <Animated.View
          style={[
            styles.chevronWrap,
            { transform: [{ rotate: chevronRotation }] },
          ]}
        >
          <CoachGlyph name="chevronDown" color={c.studyMuted} size={14} />
        </Animated.View>
      </MotionPressable>
      {open ? (
        <View style={styles.lines}>
          {shown.map((line) => (
            <View key={line.text} style={[styles.line, { backgroundColor: c.inputBg }]}>
              <View style={styles.lineText}>
                <Text style={[styles.text, { color: c.ink }]}>{line.text}</Text>
                {line.translation ? (
                  <Text style={[styles.translation, { color: c.inkLight }]}>{line.translation}</Text>
                ) : null}
              </View>
              <View style={styles.lineActions}>
                <MotionPressable
                  accessibilityRole="button"
                  accessibilityLabel={`${t('coachFollowAlong')}: ${line.text}`}
                  hitSlop={4}
                  onPress={() => onSpeak(line.text)}
                  style={[
                    styles.actionChip,
                    { borderColor: c.border, backgroundColor: c.studyCard },
                  ]}
                >
                  <CoachGlyph name="speaker" color={c.accent} size={12} />
                  <Text style={[styles.actionText, { color: c.accent }]}>
                    {t('coachFollowAlong')}
                  </Text>
                </MotionPressable>
                {onUseLine ? (
                  <MotionPressable
                    accessibilityRole="button"
                    accessibilityLabel={t('coachInsertSuggestion')}
                    hitSlop={4}
                    onPress={() => onUseLine(line.text)}
                    style={[
                      styles.actionChip,
                      { borderColor: c.border, backgroundColor: c.studyCard },
                    ]}
                  >
                    <CoachGlyph name="edit" color={c.inkLight} size={12} />
                    <Text style={[styles.actionText, { color: c.inkLight }]}>
                      {t('coachFillSuggestion')}
                    </Text>
                  </MotionPressable>
                ) : null}
              </View>
            </View>
          ))}
        </View>
      ) : (
        // 折叠状态下预览行也要能点开 —— 用户点的是那张卡，而不是那一行小标题。
        <MotionPressable accessibilityRole="button" hitSlop={6} onPress={toggle}>
          <Text numberOfLines={1} style={[styles.preview, { color: c.studyMuted }]}>{shown[0].text}</Text>
        </MotionPressable>
      )}
    </View>
  );
}

const styles = StyleSheet.create({
  card: { borderWidth: 1, borderLeftWidth: 3, borderRadius: 16, padding: 15, marginTop: 10 },
  // 并进教练气泡时不再画自己的边框/背景，只留一条上分隔线。
  embedded: { marginTop: 10, paddingTop: 10, borderTopWidth: StyleSheet.hairlineWidth },
  header: { flexDirection: 'row', alignItems: 'center', gap: 7, minHeight: 28 },
  headerText: { fontSize: 11, fontWeight: '700', letterSpacing: 0.5 },
  chevronWrap: { marginLeft: 'auto' },
  preview: { fontSize: 12, lineHeight: 18, marginTop: 7, paddingRight: 12 },
  lines: { marginTop: 10, gap: 8 },
  line: {
    borderRadius: 12,
    paddingLeft: 11,
    paddingRight: 8,
    paddingVertical: 8,
    gap: 8,
  },
  lineText: { minWidth: 0 },
  text: { fontSize: 13.5, lineHeight: 20, fontWeight: '600' },
  translation: { fontSize: 11.5, lineHeight: 17, marginTop: 2 },
  lineActions: { flexDirection: 'row', alignItems: 'center', gap: 6 },
  actionChip: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 4,
    borderRadius: 999,
    borderWidth: StyleSheet.hairlineWidth,
    paddingHorizontal: 9,
    paddingVertical: 5,
  },
  actionText: { fontSize: 10.5, fontWeight: '600' },
});
