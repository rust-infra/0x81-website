import { useRef, type ReactNode } from 'react';
import {
  Animated,
  Easing,
  Pressable,
  type PressableProps,
  type StyleProp,
  type ViewStyle,
} from 'react-native';
import { useReducedMotion } from '../lib/motion';

const AnimatedPressable = Animated.createAnimatedComponent(Pressable);

type MotionPressableProps = Omit<PressableProps, 'style' | 'children'> & {
  style?: StyleProp<ViewStyle>;
  children?: ReactNode;
  scaleTo?: number;
};

/**
 * 带按压过渡的 Pressable：按下时轻微缩小并降低透明度，松手回弹。
 * 减少动态效果开启时直接切换，不播放弹簧动画。
 */
export function MotionPressable({
  style,
  scaleTo = 0.98,
  children,
  disabled,
  onPressIn,
  onPressOut,
  ...rest
}: MotionPressableProps) {
  const reduceMotion = useReducedMotion();
  const scale = useRef(new Animated.Value(1)).current;
  const opacity = useRef(new Animated.Value(1)).current;

  const animate = (pressed: boolean) => {
    const targetScale = pressed ? scaleTo : 1;
    const targetOpacity = pressed ? 0.78 : 1;
    if (reduceMotion) {
      scale.stopAnimation();
      opacity.stopAnimation();
      scale.setValue(targetScale);
      opacity.setValue(targetOpacity);
      return;
    }
    Animated.parallel([
      Animated.spring(scale, {
        toValue: targetScale,
        useNativeDriver: true,
        speed: 34,
        bounciness: 0,
      }),
      Animated.timing(opacity, {
        toValue: targetOpacity,
        duration: pressed ? 90 : 160,
        easing: Easing.out(Easing.quad),
        useNativeDriver: true,
      }),
    ]).start();
  };

  return (
    <AnimatedPressable
      {...rest}
      disabled={disabled}
      onPressIn={(event) => {
        if (!disabled) animate(true);
        onPressIn?.(event);
      }}
      onPressOut={(event) => {
        animate(false);
        onPressOut?.(event);
      }}
      style={[style, { opacity, transform: [{ scale }] }]}
    >
      {children}
    </AnimatedPressable>
  );
}
