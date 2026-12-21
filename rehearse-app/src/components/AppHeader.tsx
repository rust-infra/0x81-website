// 只放一个 `BackButton`——文件名是上游叫法，没跟着改名（§8.1 只改目录与端点）。
// ⚠️ 搬迁时差点把它当成「墨言首页的头部」删掉：它确实叫 AppHeader，但内容是
// 通用的返回按钮，coach 的每一个栈页都在用（CoachUi 与 session）。
import { StyleSheet, type StyleProp, type ViewStyle } from 'react-native';
import Svg, { Path } from 'react-native-svg';
import { MotionPressable } from './MotionPressable';
import { useI18n } from '../lib/i18n';
import { useTheme } from '../lib/theme-context';

export function BackButton({
  onPress,
  color,
  style,
}: {
  onPress: () => void;
  color?: string;
  style?: StyleProp<ViewStyle>;
}) {
  const { t } = useI18n();
  const { theme } = useTheme();
  const c = theme.colors;
  return (
    <MotionPressable
      accessibilityLabel={t('back')}
      accessibilityRole="button"
      hitSlop={12}
      onPress={onPress}
      style={[
        styles.button,
        { backgroundColor: c.card, borderColor: c.border },
        style,
      ]}
      scaleTo={0.92}
    >
      <Svg width={18} height={18} viewBox="0 0 24 24">
        <Path
          d="m14.5 6-6 6 6 6"
          fill="none"
          stroke={color ?? c.inkLight}
          strokeWidth={2}
          strokeLinecap="round"
          strokeLinejoin="round"
        />
      </Svg>
    </MotionPressable>
  );
}

const styles = StyleSheet.create({
  button: {
    width: 34,
    height: 34,
    borderRadius: 17,
    borderWidth: 1,
    alignItems: 'center',
    justifyContent: 'center',
  },
});
