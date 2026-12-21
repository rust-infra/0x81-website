import { Children, type ReactNode } from 'react';
import {
  StyleSheet,
  Text,
  View,
  type StyleProp,
  type ViewStyle,
} from 'react-native';
import Svg, { Circle, Path, Polygon, Rect } from 'react-native-svg';
import { MotionPressable } from '../MotionPressable';
import { BackButton } from '../AppHeader';
import { getHomeColors } from '../../lib/cozy-theme';
import { useTheme } from '../../lib/theme-context';

export type CoachGlyphName =
  | 'alert'
  | 'arrowRight'
  | 'camera'
  | 'chat'
  | 'check'
  | 'chevronDown'
  | 'chevronUp'
  | 'clock'
  | 'close'
  | 'copy'
  | 'deadline'
  | 'design'
  | 'edit'
  | 'file'
  | 'fox'
  | 'history'
  | 'image'
  | 'keyboard'
  | 'lock'
  | 'manager'
  | 'mic'
  | 'micOff'
  | 'minus'
  | 'person'
  | 'play'
  | 'pause'
  | 'plus'
  | 'prev'
  | 'next'
  | 'prevEp'
  | 'nextEp'
  | 'sliders'
  | 'review'
  | 'search'
  | 'send'
  | 'spark'
  | 'speaker'
  | 'standup'
  | 'stop'
  | 'text'
  | 'trash';

export function CoachGlyph({
  name,
  color,
  size = 19,
}: {
  name: CoachGlyphName;
  color: string;
  size?: number;
}) {
  const common = {
    fill: 'none',
    stroke: color,
    strokeWidth: 1.8,
    strokeLinecap: 'round' as const,
    strokeLinejoin: 'round' as const,
  };
  let content: ReactNode = null;
  switch (name) {
    case 'chat':
      content = (
        <>
          <Path {...common} d="M4 6.5h16v11H8.5L4 21z" />
          <Circle cx="9.5" cy="12" r=".8" fill={color} stroke="none" />
          <Circle cx="14.5" cy="12" r=".8" fill={color} stroke="none" />
          <Path {...common} d="M11 14.4c.6.5 1.4.5 2 0" />
        </>
      );
      break;
    case 'person':
      content = (
        <>
          <Circle {...common} cx="12" cy="8" r="3.2" />
          <Path {...common} d="M5.5 20c.6-4 3.3-6 6.5-6s5.9 2 6.5 6" />
        </>
      );
      break;
    case 'manager':
      content = (
        <>
          <Rect {...common} x="3.5" y="5" width="17" height="14" rx="3" />
          <Path {...common} d="M8 20v2M16 20v2" />
          <Circle cx="10" cy="11" r=".8" fill={color} stroke="none" />
          <Circle cx="14" cy="11" r=".8" fill={color} stroke="none" />
          <Path {...common} d="M10.4 13.8c.9.7 2.3.7 3.2 0" />
        </>
      );
      break;
    case 'search':
      content = (
        <>
          <Circle {...common} cx="11" cy="11" r="6" />
          <Path {...common} d="m15.5 15.5 4 4" />
        </>
      );
      break;
    case 'standup':
      content = (
        <>
          <Path {...common} d="M4 5.5h16v10H8.5L4 19z" />
          <Path {...common} d="M8 9.5h8M8 12h5" />
        </>
      );
      break;
    case 'review':
      content = (
        <>
          <Path {...common} d="M7 4.5h10v15H7z" />
          <Path {...common} d="M9.5 8h5M9.5 11h5M9.5 14h3" />
        </>
      );
      break;
    case 'design':
      content = (
        <>
          <Path {...common} d="M12 3.5 20.5 12 12 20.5 3.5 12z" />
          <Circle {...common} cx="12" cy="12" r="2.6" />
        </>
      );
      break;
    case 'alert':
      content = (
        <>
          <Polygon {...common} points="12,3.5 21,20 3,20" />
          <Path {...common} d="M12 9v5M12 17.2v.1" />
        </>
      );
      break;
    case 'deadline':
      content = (
        <>
          <Path {...common} d="M12 4v16M5 8h14" />
          <Path {...common} d="M5 8 2.5 14h5zM19 8l-2.5 6h5z" />
        </>
      );
      break;
    case 'plus':
      content = <Path {...common} d="M12 6v12M6 12h12" />;
      break;
    case 'minus':
      content = <Path {...common} d="M6 12h12" />;
      break;
    case 'camera':
      content = (
        <>
          <Path {...common} d="M4 7.5h4l1.4-2h5.2l1.4 2h4v11H4z" />
          <Circle {...common} cx="12" cy="13" r="3.2" />
        </>
      );
      break;
    case 'image':
      content = (
        <>
          <Rect {...common} x="3.5" y="4.5" width="17" height="15" rx="2.5" />
          <Circle cx="9" cy="9.5" r="1.2" fill={color} stroke="none" />
          <Path {...common} d="m5.5 17 4.4-4.2 3.2 3 2.2-2 3.2 3.2" />
        </>
      );
      break;
    case 'file':
      content = (
        <>
          <Path {...common} d="M6.5 3.5h7l4 4v13h-11z" />
          <Path {...common} d="M13.5 3.5v4h4M9.5 12h5M9.5 15h5" />
        </>
      );
      break;
    case 'text':
      content = (
        <>
          <Path {...common} d="M4 6h16v12H4z" />
          <Path {...common} d="M7 9h10M7 12h8M7 15h5" />
        </>
      );
      break;
    case 'clock':
      content = (
        <>
          <Circle {...common} cx="12" cy="12" r="8" />
          <Path {...common} d="M12 7.5V12l3 2" />
        </>
      );
      break;
    case 'history':
      content = (
        <>
          <Circle {...common} cx="12" cy="12" r="7" />
          <Path {...common} d="M12 8v4l3 2M5.5 6.5 8 9" />
        </>
      );
      break;
    case 'mic':
      content = (
        <>
          <Rect {...common} x="9" y="3" width="6" height="11" rx="3" />
          <Path {...common} d="M5.5 11a6.5 6.5 0 0 0 13 0M12 17.5V21" />
        </>
      );
      break;
    case 'micOff':
      content = (
        <>
          <Path {...common} d="M9 5.5a3 3 0 0 1 6 0V11M9 8v3a3 3 0 0 0 4.6 2.5" />
          <Path {...common} d="M5.5 11a6.5 6.5 0 0 0 11 4.7M12 17.5V21M4 4l16 16" />
        </>
      );
      break;
    case 'keyboard':
      content = (
        <>
          <Rect {...common} x="3.5" y="6.5" width="17" height="11" rx="2.5" />
          <Path {...common} d="M7 10h.1M10 10h.1M13 10h.1M16 10h.1M7 13h.1M10 13h7M17 13h.1" />
        </>
      );
      break;
    case 'spark':
      content = (
        <>
          <Path {...common} d="M12 3v4M12 17v4M3 12h4M17 12h4" />
          <Path {...common} d="m5.6 5.6 2.8 2.8M15.6 15.6l2.8 2.8M18.4 5.6l-2.8 2.8M8.4 15.6l-2.8 2.8" />
        </>
      );
      break;
    case 'stop':
      content = <Rect {...common} x="8" y="8" width="8" height="8" rx="1.5" />;
      break;
    case 'check':
      content = <Path {...common} d="m5.5 12.5 4 4 9-10" />;
      break;
    case 'arrowRight':
      content = <Path {...common} d="m9 5 7 7-7 7" />;
      break;
    case 'chevronUp':
      content = <Path {...common} d="m6 15 6-6 6 6" />;
      break;
    case 'chevronDown':
      content = <Path {...common} d="m6 9 6 6 6-6" />;
      break;
    case 'close':
      content = <Path {...common} d="M7 7l10 10M17 7 7 17" />;
      break;
    case 'copy':
      content = (
        <>
          <Rect {...common} x="9" y="9" width="10.5" height="10.5" rx="2.2" />
          <Path {...common} d="M6.5 15H5.8a2 2 0 0 1-2-2V5.8a2 2 0 0 1 2-2H13a2 2 0 0 1 2 2v.7" />
        </>
      );
      break;
    case 'edit':
      content = (
        <>
          <Path {...common} d="M12 20h8" />
          <Path {...common} d="M16.5 3.8a2.1 2.1 0 0 1 3 3L7 19.3 3 20l.7-4z" />
        </>
      );
      break;
    case 'lock':
      content = (
        <>
          <Rect {...common} x="5.5" y="11" width="13" height="9.5" rx="2.5" />
          <Path {...common} d="M8.5 11V7.8a3.5 3.5 0 0 1 7 0V11" />
        </>
      );
      break;
    case 'send':
      content = <Path {...common} d="M12 19V5M6.5 10.5 12 5l5.5 5.5" />;
      break;
    case 'speaker':
      content = (
        <>
          <Path {...common} d="M4 9.5v5h3.8L13 18.8V5.2L7.8 9.5z" />
          <Path {...common} d="M16.5 9a4.5 4.5 0 0 1 0 6M19.2 6.8a8 8 0 0 1 0 10.4" />
        </>
      );
      break;
    case 'play':
      content = <Polygon points="8,5 19,12 8,19" fill={color} stroke="none" />;
      break;
    case 'pause':
      content = <Path {...common} strokeWidth={3} d="M8 5v14M16 5v14" />;
      break;
    case 'prevEp':
      content = (
        <>
          <Path {...common} d="M6 5v14" />
          <Polygon points="18,6 10,12 18,18" fill={color} stroke="none" />
        </>
      );
      break;
    case 'nextEp':
      content = (
        <>
          <Path {...common} d="M18 5v14" />
          <Polygon points="6,6 14,12 6,18" fill={color} stroke="none" />
        </>
      );
      break;
    case 'prev':
      content = <Path {...common} d="m14.5 6-6 6 6 6" />;
      break;
    case 'next':
      content = <Path {...common} d="m9.5 6 6 6-6 6" />;
      break;
    case 'sliders':
      content = (
        <>
          <Path {...common} d="M4 7h9M17 7h3M4 17h3M11 17h9" />
          <Circle {...common} cx="15" cy="7" r="2" />
          <Circle {...common} cx="9" cy="17" r="2" />
        </>
      );
      break;
    case 'fox':
      content = (
        <>
          <Path {...common} d="M4 4l4 3h8l4-3v7c0 5-3.5 9-8 9s-8-4-8-9V4z" />
          <Circle cx="9" cy="12" r=".9" fill={color} stroke="none" />
          <Circle cx="15" cy="12" r=".9" fill={color} stroke="none" />
          <Path {...common} d="M10 16c1.2.8 2.8.8 4 0" />
        </>
      );
      break;
    case 'trash':
      content = (
        <>
          <Path {...common} d="M4.5 7h15" />
          <Path {...common} d="M9.5 7V5.2c0-.7.5-1.2 1.2-1.2h2.6c.7 0 1.2.5 1.2 1.2V7" />
          <Path {...common} d="M6.8 7l.8 11.8c.1.9.8 1.7 1.7 1.7h5.4c.9 0 1.6-.8 1.7-1.7L17.2 7" />
          <Path {...common} d="M10.2 11v5.2M13.8 11v5.2" />
        </>
      );
      break;
  }
  return (
    <Svg width={size} height={size} viewBox="0 0 24 24">
      {content}
    </Svg>
  );
}

export function CoachHeader({
  title,
  onBack,
  right,
  style,
}: {
  title: string;
  onBack?: () => void;
  right?: ReactNode;
  /** 兼容旧调用方；Cozy Diorama 统一使用系统粗体圆润字重，不再使用衬线体。 */
  serifTitle?: boolean;
  style?: StyleProp<ViewStyle>;
}) {
  const { theme } = useTheme();
  const c = theme.colors;
  return (
    <View style={[styles.header, style]}>
      {onBack ? <BackButton onPress={onBack} /> : <View style={styles.back} />}
      <Text numberOfLines={1} style={[styles.headerTitle, { color: c.ink }]}>
        {title}
      </Text>
      <View style={styles.headerRight}>{right}</View>
    </View>
  );
}

export function SectionLabel({ children, action }: { children: ReactNode; action?: ReactNode }) {
  const { theme } = useTheme();
  const c = theme.colors;
  return (
    <View style={styles.sectionRow}>
      <Text style={[styles.sectionText, { color: c.ink }]}>{children}</Text>
      <View style={[styles.sectionLine, { backgroundColor: c.divider }]} />
      {action}
    </View>
  );
}

export function CoachGroup({ children }: { children: ReactNode }) {
  const { theme } = useTheme();
  const c = theme.colors;
  const items = Children.toArray(children);
  return (
    <View
      style={[
        styles.groupShadow,
        { shadowColor: c.ink, shadowOpacity: 0.06, shadowRadius: 14, shadowOffset: { width: 0, height: 6 } },
      ]}
    >
      <View style={[styles.group, { backgroundColor: c.card, borderColor: c.border }]}>
        {items.map((child, index) => (
          <View
            key={index}
            style={[
              index > 0
                ? { borderTopWidth: StyleSheet.hairlineWidth, borderTopColor: c.divider }
                : null,
            ]}
          >
            {child}
          </View>
        ))}
      </View>
    </View>
  );
}

export type CoachTone = 'neutral' | 'terra' | 'amber' | 'sky' | 'sage' | 'violet';

export function getCoachToneColors(
  palette: ReturnType<typeof getHomeColors>,
  tone: CoachTone
): { bg: string; fg: string } {
  switch (tone) {
    case 'terra':
      return { bg: palette.accentSoft, fg: palette.accentDeep };
    case 'amber':
      return { bg: palette.amberSoft, fg: palette.amberDeep };
    case 'sky':
      return { bg: palette.skySoft, fg: palette.skyDeep };
    case 'sage':
      return { bg: palette.sageSoft, fg: palette.sageDeep };
    case 'violet':
      return { bg: palette.violetSoft, fg: palette.violetDeep };
    default:
      return { bg: palette.chipBg, fg: palette.inkSoft };
  }
}

export function CoachRow({
  icon,
  title,
  subtitle,
  meta,
  badge,
  right,
  onPress,
  selected,
  dashed,
  plain,
  tone,
}: {
  icon?: CoachGlyphName | ReactNode;
  title: string;
  subtitle?: string;
  meta?: string;
  badge?: string;
  right?: ReactNode;
  onPress?: () => void;
  selected?: boolean;
  dashed?: boolean;
  plain?: boolean;
  tone?: CoachTone;
}) {
  const { theme, themeName } = useTheme();
  const c = theme.colors;
  const palette = getHomeColors(themeName ?? theme.name);
  const toneColors = tone ? getCoachToneColors(palette, tone) : null;
  const iconNode =
    typeof icon === 'string'
      ? (
          <CoachGlyph
            name={icon as CoachGlyphName}
            color={toneColors ? toneColors.fg : selected ? c.accent : c.inkLight}
            size={18}
          />
        )
      : icon;
  const hasRight = right !== undefined && right !== null && right !== false;
  const compactSubline = hasRight
    ? [meta, subtitle].filter(Boolean).join(' · ')
    : subtitle;

  const mainContent = (
    <>
      {iconNode ? (
        <View
          style={[
            styles.rowIcon,
            plain && styles.rowIconPlain,
            {
              backgroundColor: toneColors
                ? toneColors.bg
                : dashed || selected
                  ? c.accentLight
                  : c.tagBg,
            },
          ]}
        >
          {iconNode}
        </View>
      ) : null}
      <View style={styles.rowBody}>
        <View style={styles.rowTitleLine}>
          <Text numberOfLines={1} style={[styles.rowTitle, { color: c.ink }]}>
            {title}
          </Text>
          {badge ? (
            <Text
              style={[
                styles.badge,
                { color: palette.sageDeep, backgroundColor: palette.sageSoft },
              ]}
            >
              {badge}
            </Text>
          ) : null}
          {!hasRight && meta ? (
            <Text numberOfLines={1} style={[styles.rowMeta, { color: c.inkMuted }]}>
              {meta}
            </Text>
          ) : null}
        </View>
        {compactSubline ? (
          <Text numberOfLines={1} style={[styles.rowSubtitle, { color: c.inkMuted }]}>
            {compactSubline}
          </Text>
        ) : null}
      </View>
    </>
  );

  // 右侧带独立交互按钮时，必须与主行 Pressable 做成兄弟节点（不能按钮套按钮），
  // 既避免 Web 端非法嵌套 <button>，也彻底防止点编辑/删除时冒泡误触发整行开练。
  if (onPress && hasRight) {
    return (
      <View
        style={[
          styles.splitRow,
          dashed && styles.dashed,
          selected && { backgroundColor: c.accentLight },
          dashed && { backgroundColor: c.card, borderColor: c.accent },
        ]}
      >
        <MotionPressable
          accessibilityRole="button"
          onPress={onPress}
          style={styles.splitRowMain}
        >
          {mainContent}
        </MotionPressable>
        <View style={styles.splitRowRight}>{right}</View>
      </View>
    );
  }

  const rowStyle = [
    styles.row,
    dashed && styles.dashed,
    selected && { backgroundColor: c.accentLight },
    dashed && { backgroundColor: c.card, borderColor: c.accent },
  ];
  if (onPress) {
    return (
      <MotionPressable
        accessibilityRole="button"
        onPress={onPress}
        style={rowStyle}
      >
        {mainContent}
      </MotionPressable>
    );
  }
  return (
    <View style={rowStyle}>
      {mainContent}
      {right}
    </View>
  );
}

export function CoachRowAction({
  icon,
  label,
  onPress,
  testID,
}: {
  icon: CoachGlyphName;
  label: string;
  onPress: () => void;
  testID?: string;
}) {
  const { theme } = useTheme();
  const c = theme.colors;
  return (
    <MotionPressable
      testID={testID}
      accessibilityRole="button"
      accessibilityLabel={label}
      hitSlop={4}
      onPress={onPress}
      scaleTo={0.92}
      style={styles.rowAction}
    >
      <CoachGlyph name={icon} color={c.inkMuted} size={16.5} />
    </MotionPressable>
  );
}

export function PrimaryButton({
  label,
  onPress,
  disabled,
  variant = 'default',
}: {
  label: string;
  onPress: () => void;
  disabled?: boolean;
  variant?: 'accent' | 'default';
}) {
  const { theme } = useTheme();
  const c = theme.colors;
  const accent = variant === 'accent';
  return (
    <MotionPressable
      accessibilityRole="button"
      disabled={disabled}
      onPress={onPress}
      style={[
        styles.primary,
        {
          backgroundColor: disabled ? c.inkMuted : accent ? c.accent : c.buttonBg,
        },
      ]}
    >
      <Text style={[styles.primaryText, { color: accent ? '#FFF9EF' : c.buttonText }]}>
        {label}
      </Text>
    </MotionPressable>
  );
}

export function SecondaryButton({
  label,
  onPress,
  disabled,
}: {
  label: string;
  onPress: () => void;
  disabled?: boolean;
}) {
  const { theme } = useTheme();
  const c = theme.colors;
  return (
    <MotionPressable
      accessibilityRole="button"
      disabled={disabled}
      onPress={onPress}
      style={[styles.secondary, { borderColor: c.border, backgroundColor: c.card }]}
    >
      <Text style={{ color: disabled ? c.inkMuted : c.ink, fontWeight: '800', fontSize: 14 }}>
        {label}
      </Text>
    </MotionPressable>
  );
}

const styles = StyleSheet.create({
  header: {
    minHeight: 46,
    paddingHorizontal: 16,
    paddingTop: 4,
    paddingBottom: 10,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 10,
  },
  back: { width: 34, height: 34 },
  headerTitle: { flex: 1, fontSize: 17, fontWeight: '900', letterSpacing: -0.1 },
  headerRight: { minWidth: 34, alignItems: 'flex-end' },
  sectionRow: { flexDirection: 'row', alignItems: 'center', gap: 7, marginTop: 15, marginBottom: 7 },
  sectionText: { fontSize: 12.5, fontWeight: '900', letterSpacing: 0 },
  sectionLine: { flex: 1, height: 1 },
  groupShadow: { borderRadius: 20 },
  group: { borderWidth: 1, borderRadius: 20, overflow: 'hidden' },
  row: {
    minHeight: 56,
    paddingHorizontal: 13,
    paddingVertical: 10,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 10,
  },
  splitRow: {
    minHeight: 56,
    flexDirection: 'row',
    alignItems: 'center',
  },
  splitRowMain: {
    flex: 1,
    minWidth: 0,
    minHeight: 56,
    paddingLeft: 13,
    paddingRight: 6,
    paddingVertical: 10,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 10,
  },
  splitRowRight: {
    flexDirection: 'row',
    alignItems: 'center',
    paddingRight: 7,
    gap: 2,
    flexShrink: 0,
  },
  rowAction: {
    width: 36,
    height: 44,
    borderRadius: 10,
    alignItems: 'center',
    justifyContent: 'center',
  },
  dashed: { borderWidth: 1.5, borderStyle: 'dashed', borderRadius: 20, marginTop: 0 },
  rowIcon: {
    width: 34,
    height: 34,
    borderRadius: 12,
    alignItems: 'center',
    justifyContent: 'center',
    flexShrink: 0,
  },
  rowIconPlain: { width: 20, backgroundColor: 'transparent', borderRadius: 0 },
  rowBody: { flex: 1, minWidth: 0 },
  rowTitleLine: { flexDirection: 'row', alignItems: 'center', gap: 6 },
  rowTitle: { fontSize: 14, fontWeight: '800', flexShrink: 1 },
  rowMeta: { marginLeft: 'auto', fontSize: 10.5, flexShrink: 0, fontVariant: ['tabular-nums'] },
  rowSubtitle: { fontSize: 11.5, lineHeight: 16, marginTop: 3, fontVariant: ['tabular-nums'] },
  badge: {
    fontSize: 10,
    fontWeight: '800',
    borderRadius: 999,
    overflow: 'hidden',
    paddingHorizontal: 8,
    paddingVertical: 2,
  },
  primary: { width: '100%', borderRadius: 999, paddingVertical: 14, alignItems: 'center' },
  primaryText: { fontSize: 15, fontWeight: '900' },
  secondary: {
    width: '100%',
    borderRadius: 999,
    paddingVertical: 13,
    alignItems: 'center',
    borderWidth: 1,
  },
});
