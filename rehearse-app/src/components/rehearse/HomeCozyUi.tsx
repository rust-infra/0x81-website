import { useEffect, useRef, type ReactNode } from 'react';
import {
  Animated,
  Easing,
  StyleSheet,
  Text,
  View,
  type StyleProp,
  type ViewStyle,
} from 'react-native';
import Svg, { Line } from 'react-native-svg';
import { MotionPressable } from '../MotionPressable';
import type { CozyPalette } from '../../lib/cozy-theme';
import { useI18n } from '../../lib/i18n';
import { quotaLabel } from '../../lib/rehearse-selection';
import type { CoachQuotaStatus } from '../../lib/rehearse-types';
import { CoachGlyph, type CoachGlyphName } from './CoachUi';

function splitHeroTitle(title: string): { lead: string; highlight: string } {
  const sep = title.lastIndexOf(' · ');
  if (sep > 0) {
    return { lead: title.slice(0, sep + 3), highlight: title.slice(sep + 3).trim() };
  }
  const words = title.trim().split(/\s+/);
  if (words.length > 1) {
    return {
      lead: `${words.slice(0, -1).join(' ')} `,
      highlight: words[words.length - 1],
    };
  }
  return { lead: title, highlight: '' };
}

export function BrandMark({
  colors,
  size = 37,
}: {
  colors: CozyPalette;
  size?: number;
}) {
  return (
    <View
      style={[
        styles.brandMark,
        {
          width: size,
          height: size,
          borderRadius: size / 2,
          backgroundColor: colors.brandBg,
        },
      ]}
    >
      <CoachGlyph name="mic" color={colors.brandFg} size={Math.round(size * 0.52)} />
    </View>
  );
}

export function PulseDot({
  color,
  reduceMotion,
}: {
  color: string;
  reduceMotion: boolean;
}) {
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

export function QuotaPill({
  quota,
  colors,
  compact = false,
}: {
  quota: CoachQuotaStatus | null;
  colors: CozyPalette;
  compact?: boolean;
}) {
  const { t } = useI18n();
  const unlimited = !!quota && quotaLabel(quota) === 'unlimited';
  return (
    <View
      style={[
        styles.quotaPill,
        compact && styles.quotaPillCompact,
        { backgroundColor: colors.glassBg, borderColor: colors.line },
      ]}
    >
      {!compact ? <CoachGlyph name="spark" color={colors.accent} size={12} /> : null}
      {!quota ? (
        <Text style={[styles.quotaText, { color: colors.inkMuted }]}>—</Text>
      ) : unlimited ? (
        <Text style={[styles.quotaLabel, { color: colors.inkSoft }]}>
          {t('coachUnlimited')}
        </Text>
      ) : (
        <>
          <Text style={[styles.quotaLabel, { color: colors.inkSoft }]}>
            {t('coachToday')}
          </Text>
          <Text style={[styles.quotaStrong, { color: colors.ink }]}>
            {quota.remaining ?? 0}
          </Text>
          <Text style={[styles.quotaLimit, { color: colors.inkMuted }]}>
            / {quota.limit}
          </Text>
        </>
      )}
    </View>
  );
}

export function HeroTitle({
  title,
  colors,
}: {
  title: string;
  colors: CozyPalette;
}) {
  const { lead, highlight } = splitHeroTitle(title);
  return (
    <Text style={[styles.heroTitle, { color: colors.ink }]}>
      {lead}
      {highlight ? (
        <Text
          style={[
            styles.heroTitleHl,
            { color: colors.accentDeep, backgroundColor: colors.highlightSoft },
          ]}
        >
          {highlight}
        </Text>
      ) : null}
    </Text>
  );
}

export function MetaChip({
  colors,
  icon,
  leading,
  label,
}: {
  colors: CozyPalette;
  icon?: ReactNode;
  leading?: ReactNode;
  label: string;
}) {
  if (!label) return null;
  return (
    <View style={[styles.metaChip, { backgroundColor: colors.chipBg }]}>
      {leading}
      {icon}
      <Text style={[styles.metaChipText, { color: colors.inkSoft }]}>{label}</Text>
    </View>
  );
}

export function RouteProgress({
  nodes,
  filled,
  colors,
}: {
  nodes: number;
  filled: number;
  colors: CozyPalette;
}) {
  const total = Math.max(nodes, 1);
  const filledCount = Math.max(0, Math.min(filled, total));
  const current = filledCount < total ? filledCount : -1;
  const pct =
    total <= 1
      ? 100
      : filledCount >= total
        ? 100
        : (filledCount / (total - 1)) * 100;
  return (
    <View style={styles.routeTrack}>
      <View style={[styles.routeLine, { backgroundColor: colors.line }]} />
      <View
        style={[
          styles.routeLineFill,
          { backgroundColor: colors.accent, width: `${pct}%` },
        ]}
      />
      <View style={styles.routeNodes}>
        {Array.from({ length: total }, (_, index) => (
          <View key={index} style={styles.routeSlot}>
            {index < filledCount ? (
              <View style={[styles.routeDotDone, { backgroundColor: colors.accent }]} />
            ) : index === current ? (
              <View
                style={[
                  styles.routeDotCurrent,
                  { borderColor: colors.accent, backgroundColor: colors.card },
                ]}
              />
            ) : (
              <View style={[styles.routeDotIdle, { backgroundColor: colors.line }]} />
            )}
          </View>
        ))}
      </View>
    </View>
  );
}

export function DashedRule({
  color,
  style,
}: {
  color: string;
  style?: StyleProp<ViewStyle>;
}) {
  return (
    <View style={[styles.dashedRule, style]}>
      <Svg width="100%" height="2" viewBox="0 0 100 2" preserveAspectRatio="none">
        <Line
          x1={0}
          y1={1}
          x2={100}
          y2={1}
          stroke={color}
          strokeWidth={1.5}
          strokeDasharray="2 2"
        />
      </Svg>
    </View>
  );
}

export function SectionHeading({
  title,
  colors,
  meta,
  action,
  onAction,
  actionLabel,
  withArrow = false,
  large = false,
}: {
  title: string;
  colors: CozyPalette;
  meta?: string;
  action?: string;
  onAction?: () => void;
  actionLabel?: string;
  withArrow?: boolean;
  large?: boolean;
}) {
  const trailing =
    action && onAction ? (
      <MotionPressable
        accessibilityRole="button"
        accessibilityLabel={actionLabel ?? action}
        hitSlop={8}
        onPress={onAction}
        scaleTo={0.94}
        style={styles.sectionAction}
      >
        <Text style={[styles.sectionActionText, { color: colors.accentDeep }]}>
          {action}
        </Text>
        {withArrow ? (
          <CoachGlyph name="arrowRight" color={colors.accentDeep} size={11} />
        ) : null}
      </MotionPressable>
    ) : meta ? (
      <Text style={[styles.sectionMeta, { color: colors.inkMuted }]}>{meta}</Text>
    ) : null;

  if (large && trailing) {
    return (
      <View style={styles.sectionHeadLarge}>
        <View style={styles.sectionHeadRow}>
          <Text style={[styles.sectionTitle, { color: colors.ink }]}>{title}</Text>
          <View style={[styles.sectionRule, { backgroundColor: colors.line }]} />
        </View>
        <View style={styles.sectionTrailingRow}>{trailing}</View>
      </View>
    );
  }

  return (
    <View style={styles.sectionHead}>
      <Text style={[styles.sectionTitle, { color: colors.ink }]}>{title}</Text>
      <View style={[styles.sectionRule, { backgroundColor: colors.line }]} />
      {trailing}
    </View>
  );
}

export function ModeTile({
  colors,
  wide,
  icon,
  iconBg,
  iconColor,
  background,
  title,
  desc,
  onPress,
}: {
  colors: CozyPalette;
  wide: boolean;
  icon: CoachGlyphName;
  iconBg: string;
  iconColor: string;
  background: string;
  title: string;
  desc: string;
  onPress: () => void;
}) {
  if (wide) {
    return (
      <MotionPressable
        accessibilityRole="button"
        accessibilityLabel={`${title}, ${desc}`}
        onPress={onPress}
        scaleTo={0.98}
        style={[
          styles.modeTileWide,
          { backgroundColor: background, borderColor: colors.tileBorder },
        ]}
      >
        <View style={[styles.modeIcon, { backgroundColor: iconBg }]}>
          <CoachGlyph name={icon} color={iconColor} size={16} />
        </View>
        <View style={styles.modeWideCopy}>
          <Text style={[styles.modeTitleWide, { color: colors.ink }]}>{title}</Text>
          <Text style={[styles.modeDesc, { color: colors.inkMuted }]}>{desc}</Text>
        </View>
        <CoachGlyph name="arrowRight" color={colors.inkMuted} size={14} />
      </MotionPressable>
    );
  }
  return (
    <MotionPressable
      accessibilityRole="button"
      accessibilityLabel={`${title}, ${desc}`}
      onPress={onPress}
      scaleTo={0.97}
      style={[
        styles.modeTile,
        { backgroundColor: background, borderColor: colors.tileBorder },
      ]}
    >
      <View style={styles.modeTop}>
        <View style={[styles.modeIcon, { backgroundColor: iconBg }]}>
          <CoachGlyph name={icon} color={iconColor} size={16} />
        </View>
        <CoachGlyph name="arrowRight" color={colors.inkMuted} size={13} />
      </View>
      <Text style={[styles.modeTitle, { color: colors.ink }]}>{title}</Text>
      <Text style={[styles.modeDesc, { color: colors.inkMuted }]}>{desc}</Text>
    </MotionPressable>
  );
}

export function ScenarioRow({
  icon,
  tint,
  title,
  subtitle,
  meta,
  badge,
  right,
  onPress,
  colors,
}: {
  icon: CoachGlyphName;
  tint: { bg: string; fg: string };
  title: string;
  subtitle?: string;
  meta?: string;
  badge?: string;
  right?: ReactNode;
  onPress: () => void;
  colors: CozyPalette;
}) {
  return (
    <View style={styles.rowWrap}>
      <MotionPressable
        accessibilityRole="button"
        accessibilityLabel={title}
        onPress={onPress}
        scaleTo={0.99}
        style={styles.rowMain}
      >
        <View style={[styles.rowIcon, { backgroundColor: tint.bg }]}>
          <CoachGlyph name={icon} color={tint.fg} size={17} />
        </View>
        <View style={styles.rowBody}>
          <View style={styles.rowTitleLine}>
            <Text style={[styles.rowTitle, { color: colors.ink }]}>{title}</Text>
            {badge ? (
              <Text
                style={[
                  styles.rowBadge,
                  { color: colors.accentDeep, backgroundColor: colors.accentSoft },
                ]}
              >
                {badge}
              </Text>
            ) : null}
          </View>
          {subtitle ? (
            <Text style={[styles.rowDesc, { color: colors.inkSoft }]}>{subtitle}</Text>
          ) : null}
          {meta ? (
            <Text style={[styles.rowMeta, { color: colors.inkMuted }]}>{meta}</Text>
          ) : null}
        </View>
      </MotionPressable>
      {right ? <View style={styles.rowRight}>{right}</View> : null}
    </View>
  );
}

export function RowIconButton({
  icon,
  label,
  onPress,
  testID,
  colors,
}: {
  icon: CoachGlyphName;
  label: string;
  onPress: () => void;
  testID?: string;
  colors: CozyPalette;
}) {
  return (
    <MotionPressable
      testID={testID}
      accessibilityRole="button"
      accessibilityLabel={label}
      hitSlop={6}
      onPress={onPress}
      scaleTo={0.9}
      style={[
        styles.rowIconButton,
        { backgroundColor: colors.cardAlt, borderColor: colors.line },
      ]}
    >
      <CoachGlyph name={icon} color={colors.inkMuted} size={13} />
    </MotionPressable>
  );
}

export function JournalCard({
  colors,
  index,
  title,
  dateLabel,
  meta,
  stamp,
  onPress,
}: {
  colors: CozyPalette;
  index: number;
  title: string;
  dateLabel: string;
  meta: string;
  stamp: string;
  onPress: () => void;
}) {
  const tint = colors.journalTints[index % colors.journalTints.length];
  return (
    <MotionPressable
      accessibilityRole="button"
      accessibilityLabel={`${title}, ${meta}`}
      onPress={onPress}
      scaleTo={0.98}
      style={[
        styles.journalCardPress,
        {
          backgroundColor: tint.bg,
          shadowColor: colors.shadow,
          shadowOpacity: colors.shadowOpacity * 0.62,
        },
      ]}
    >
      <View
        style={[
          styles.journalCard,
          { backgroundColor: tint.bg, borderColor: colors.cardBorder },
        ]}
      >
        {dateLabel ? (
          <Text style={[styles.journalDate, { color: colors.inkMuted }]}>
            {dateLabel}
          </Text>
        ) : null}
        <Text style={[styles.journalTitle, { color: colors.ink }]}>{title}</Text>
        <Text style={[styles.journalMeta, { color: colors.inkSoft }]}>{meta}</Text>
        <View style={[styles.stamp, { borderColor: tint.stamp }]}>
          <View style={[styles.stampInner, { borderColor: tint.stamp }]}>
            <Text style={[styles.stampText, { color: tint.stamp }]}>{stamp}</Text>
            <Text style={[styles.stampSmall, { color: tint.stamp }]}>LOG</Text>
          </View>
        </View>
        <DashedRule color={colors.perforation} style={styles.journalPerf} />
        <View style={styles.journalFoot}>
          <Text style={[styles.journalLog, { color: colors.inkMuted }]}>
            REHEARSAL LOG
          </Text>
          <View style={styles.journalBars}>
            {[5, 9, 6, 11, 7].map((height, barIndex) => (
              <View
                key={barIndex}
                style={[
                  styles.journalBar,
                  { height, backgroundColor: colors.inkSoft },
                ]}
              />
            ))}
          </View>
        </View>
      </View>
    </MotionPressable>
  );
}

const styles = StyleSheet.create({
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
  brandMark: {
    alignItems: 'center',
    justifyContent: 'center',
    flexShrink: 0,
    shadowColor: '#B64A35',
    shadowOpacity: 0.28,
    shadowRadius: 6,
    shadowOffset: { width: 0, height: 3 },
    elevation: 3,
  },
  quotaPill: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 4,
    minHeight: 32,
    paddingVertical: 4,
    paddingLeft: 9,
    paddingRight: 11,
    borderRadius: 999,
    borderWidth: 1,
    flexShrink: 0,
  },
  quotaPillCompact: {
    minHeight: 29,
    paddingVertical: 3,
    paddingLeft: 10,
    paddingRight: 10,
  },
  quotaLabel: { fontSize: 10.5, lineHeight: 14, fontWeight: '700' },
  quotaStrong: {
    fontSize: 14,
    lineHeight: 17,
    fontWeight: '800',
    fontVariant: ['tabular-nums'],
  },
  quotaLimit: {
    fontSize: 10,
    lineHeight: 14,
    fontWeight: '700',
    fontVariant: ['tabular-nums'],
  },
  quotaText: { fontSize: 11, lineHeight: 14, fontWeight: '700' },
  heroTitle: {
    fontSize: 20,
    lineHeight: 26,
    fontWeight: '800',
    letterSpacing: 0,
    flexShrink: 1,
  },
  heroTitleHl: { fontWeight: '800', borderRadius: 4 },
  metaChip: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 5,
    minHeight: 26,
    paddingVertical: 5,
    paddingHorizontal: 9,
    borderRadius: 999,
    maxWidth: '100%',
    flexShrink: 1,
  },
  metaChipText: {
    fontSize: 10.5,
    lineHeight: 15,
    fontWeight: '700',
    flexShrink: 1,
  },
  routeTrack: {
    marginTop: 6,
    height: 10,
    justifyContent: 'center',
  },
  routeLine: {
    position: 'absolute',
    left: 5,
    right: 5,
    top: 4,
    height: 2,
    borderRadius: 1,
  },
  routeLineFill: {
    position: 'absolute',
    left: 5,
    top: 4,
    height: 2,
    borderRadius: 1,
  },
  routeNodes: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'center',
  },
  routeSlot: {
    width: 10,
    height: 10,
    alignItems: 'center',
    justifyContent: 'center',
  },
  routeDotDone: { width: 6, height: 6, borderRadius: 3 },
  routeDotIdle: { width: 6, height: 6, borderRadius: 3 },
  routeDotCurrent: {
    width: 10,
    height: 10,
    borderRadius: 5,
    borderWidth: 2,
  },
  dashedRule: { height: 2, width: '100%' },
  sectionHead: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 8,
    marginTop: 15,
    marginBottom: 8,
    paddingHorizontal: 2,
  },
  sectionHeadLarge: {
    marginTop: 15,
    marginBottom: 8,
    paddingHorizontal: 2,
  },
  sectionHeadRow: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 8,
  },
  sectionTrailingRow: {
    flexDirection: 'row',
    alignItems: 'center',
    marginTop: 4,
  },
  sectionTitle: {
    fontSize: 15,
    lineHeight: 20,
    fontWeight: '800',
    letterSpacing: 0.1,
    flexShrink: 0,
  },
  sectionRule: {
    flex: 1,
    height: StyleSheet.hairlineWidth,
    minWidth: 16,
  },
  sectionMeta: {
    fontSize: 10,
    lineHeight: 14,
    fontWeight: '700',
    flexShrink: 0,
  },
  sectionAction: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 2,
    paddingVertical: 4,
    paddingLeft: 6,
  },
  sectionActionText: {
    fontSize: 10.5,
    lineHeight: 15,
    fontWeight: '800',
  },
  modeTile: {
    flex: 1,
    minHeight: 96,
    borderRadius: 22,
    borderWidth: 1,
    padding: 10,
  },
  modeTileWide: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 10,
    borderRadius: 22,
    borderWidth: 1,
    paddingHorizontal: 12,
    paddingVertical: 12,
  },
  modeTop: {
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
  },
  modeIcon: {
    width: 30,
    height: 30,
    borderRadius: 11,
    alignItems: 'center',
    justifyContent: 'center',
    flexShrink: 0,
  },
  modeWideCopy: { flex: 1, minWidth: 0 },
  modeTitle: {
    marginTop: 9,
    fontSize: 12.5,
    lineHeight: 16,
    fontWeight: '800',
  },
  modeTitleWide: {
    fontSize: 13.5,
    lineHeight: 18,
    fontWeight: '800',
  },
  modeDesc: {
    marginTop: 2,
    fontSize: 10,
    lineHeight: 14,
    fontWeight: '600',
  },
  rowWrap: {
    flexDirection: 'row',
    alignItems: 'center',
    minHeight: 64,
    paddingRight: 11,
  },
  rowMain: {
    flex: 1,
    minWidth: 0,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 10,
    paddingVertical: 11,
    paddingLeft: 12,
    paddingRight: 4,
  },
  rowRight: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 5,
    flexShrink: 0,
  },
  rowIcon: {
    width: 34,
    height: 34,
    borderRadius: 13,
    alignItems: 'center',
    justifyContent: 'center',
    flexShrink: 0,
  },
  rowBody: { flex: 1, minWidth: 0 },
  rowTitleLine: {
    flexDirection: 'row',
    alignItems: 'center',
    flexWrap: 'wrap',
    gap: 6,
  },
  rowTitle: {
    fontSize: 13,
    lineHeight: 18,
    fontWeight: '800',
    flexShrink: 1,
  },
  rowBadge: {
    fontSize: 9,
    lineHeight: 11,
    fontWeight: '800',
    paddingHorizontal: 6,
    paddingVertical: 2,
    borderRadius: 999,
    overflow: 'hidden',
    letterSpacing: 0.2,
  },
  rowDesc: {
    marginTop: 2,
    fontSize: 11,
    lineHeight: 16,
    fontWeight: '500',
  },
  rowMeta: {
    marginTop: 3,
    fontSize: 10,
    lineHeight: 14,
    fontWeight: '600',
    fontVariant: ['tabular-nums'],
  },
  rowIconButton: {
    width: 28,
    height: 28,
    borderRadius: 14,
    borderWidth: 1,
    alignItems: 'center',
    justifyContent: 'center',
  },
  journalCardPress: {
    width: 214,
    borderRadius: 23,
    shadowRadius: 9,
    shadowOffset: { width: 0, height: 4 },
    elevation: 2,
  },
  journalCard: {
    minHeight: 128,
    borderRadius: 23,
    borderWidth: 1,
    paddingTop: 12,
    paddingHorizontal: 13,
    paddingBottom: 10,
    overflow: 'hidden',
  },
  journalDate: {
    fontSize: 8.6,
    lineHeight: 11,
    fontWeight: '800',
    letterSpacing: 0.8,
  },
  journalTitle: {
    marginTop: 4,
    paddingRight: 48,
    fontSize: 13.2,
    lineHeight: 17.5,
    fontWeight: '800',
  },
  journalMeta: {
    marginTop: 4,
    fontSize: 9.6,
    lineHeight: 13,
    fontWeight: '600',
  },
  stamp: {
    position: 'absolute',
    top: 11,
    right: 11,
    width: 45,
    height: 45,
    borderRadius: 23,
    borderWidth: 1.6,
    alignItems: 'center',
    justifyContent: 'center',
    transform: [{ rotate: '-9deg' }],
    opacity: 0.9,
  },
  stampInner: {
    width: 37,
    height: 37,
    borderRadius: 19,
    borderWidth: 1,
    alignItems: 'center',
    justifyContent: 'center',
  },
  stampText: {
    fontSize: 9.5,
    lineHeight: 11,
    fontWeight: '800',
    letterSpacing: 0.4,
  },
  stampSmall: {
    fontSize: 5.8,
    lineHeight: 8,
    fontWeight: '800',
    letterSpacing: 0.6,
    marginTop: 1,
  },
  journalPerf: { marginTop: 10 },
  journalFoot: {
    marginTop: 6,
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
  },
  journalLog: {
    fontSize: 8,
    lineHeight: 10,
    fontWeight: '800',
    letterSpacing: 0.7,
  },
  journalBars: {
    flexDirection: 'row',
    alignItems: 'flex-end',
    gap: 2,
    height: 11,
    opacity: 0.55,
  },
  journalBar: { width: 2, borderRadius: 1 },
});
