import { StyleSheet, View, useWindowDimensions } from 'react-native';
import Svg, {
  Circle,
  ClipPath,
  Defs,
  Ellipse,
  G,
  LinearGradient,
  Path,
  RadialGradient,
  Rect,
  Stop,
} from 'react-native-svg';
import type { CozyPalette } from '../../lib/cozy-theme';

/**
 * 首页 Hero 的微缩排练室。
 *
 * 由 `design/home-cozy-diorama.html` 的内联 SVG 场景转译到 react-native-svg：
 * 去掉 DOM 专属的 filter/blur，改用径向渐变做灯光与柔和阴影，其余构图、
 * 配色和元素保持一致。只渲染一份静态场景，避免在列表里重复放大。
 */
export function HomeDiorama({
  colors,
  dusk = false,
}: {
  colors: CozyPalette;
  dusk?: boolean;
}) {
  return (
    <Svg
      width="100%"
      height="100%"
      viewBox="0 0 720 360"
      preserveAspectRatio="xMidYMid slice"
    >
      <Defs>
        <RadialGradient id="hd-bg" cx={0.62} cy={0.3} r={0.82}>
          <Stop offset={0} stopColor="#FFF9EB" />
          <Stop offset={0.46} stopColor="#F9E6C8" />
          <Stop offset={1} stopColor="#EFD4AB" />
        </RadialGradient>
        <RadialGradient id="hd-glow-warm" cx={0.5} cy={0.5} r={0.5}>
          <Stop offset={0} stopColor="#FFE7BD" stopOpacity={0.85} />
          <Stop offset={1} stopColor="#FFE7BD" stopOpacity={0} />
        </RadialGradient>
        <RadialGradient id="hd-glow-peach" cx={0.5} cy={0.5} r={0.5}>
          <Stop offset={0} stopColor="#F7D9C2" stopOpacity={0.72} />
          <Stop offset={1} stopColor="#F7D9C2" stopOpacity={0} />
        </RadialGradient>
        <LinearGradient id="hd-wall" x1={0} y1={0} x2={0} y2={1}>
          <Stop offset={0} stopColor="#FFFAEF" />
          <Stop offset={1} stopColor="#F6E5C8" />
        </LinearGradient>
        <LinearGradient id="hd-sky" x1={0} y1={0} x2={0} y2={1}>
          <Stop offset={0} stopColor="#BBE1F2" />
          <Stop offset={0.42} stopColor="#E6ECEF" />
          <Stop offset={0.76} stopColor="#FFE0B2" />
          <Stop offset={1} stopColor="#FFD294" />
        </LinearGradient>
        <LinearGradient id="hd-floor" x1={0} y1={0} x2={0} y2={1}>
          <Stop offset={0} stopColor="#F1CB93" />
          <Stop offset={0.55} stopColor="#E3AE6E" />
          <Stop offset={1} stopColor="#D79757" />
        </LinearGradient>
        <LinearGradient id="hd-floor-edge" x1={0} y1={0} x2={0} y2={1}>
          <Stop offset={0} stopColor="#BD7F48" />
          <Stop offset={1} stopColor="#9C6638" />
        </LinearGradient>
        <RadialGradient id="hd-rug" cx={0.45} cy={0.34} r={0.72}>
          <Stop offset={0} stopColor="#DEE8CA" />
          <Stop offset={1} stopColor="#C2D2A6" />
        </RadialGradient>
        <LinearGradient id="hd-beam" x1={0} y1={0} x2={1} y2={1}>
          <Stop offset={0} stopColor="#FFF6DA" stopOpacity={0.85} />
          <Stop offset={1} stopColor="#FFE8B8" stopOpacity={0} />
        </LinearGradient>
        <RadialGradient id="hd-lamp-glow" cx={0.5} cy={0.5} r={0.5}>
          <Stop offset={0} stopColor="#FFE8B4" stopOpacity={0.98} />
          <Stop offset={0.42} stopColor="#FFD889" stopOpacity={0.55} />
          <Stop offset={1} stopColor="#FFD889" stopOpacity={0} />
        </RadialGradient>
        <LinearGradient id="hd-shade" x1={0} y1={0} x2={1} y2={1}>
          <Stop offset={0} stopColor="#EC8664" />
          <Stop offset={1} stopColor="#C84E39" />
        </LinearGradient>
        <LinearGradient id="hd-brass" x1={0} y1={0} x2={1} y2={1}>
          <Stop offset={0} stopColor="#ECBD7E" />
          <Stop offset={1} stopColor="#B6773E" />
        </LinearGradient>
        <LinearGradient id="hd-pot" x1={0} y1={0} x2={1} y2={1}>
          <Stop offset={0} stopColor="#D98F68" />
          <Stop offset={1} stopColor="#B65F42" />
        </LinearGradient>
        <LinearGradient id="hd-dusk" x1={0} y1={0} x2={0} y2={1}>
          <Stop offset={0} stopColor="#FFBC84" stopOpacity={0.14} />
          <Stop offset={0.6} stopColor="#616796" stopOpacity={0.22} />
          <Stop offset={1} stopColor="#616796" stopOpacity={0} />
        </LinearGradient>
        <LinearGradient id="hd-mist" x1={0} y1={0} x2={0} y2={1}>
          <Stop offset={0} stopColor={colors.card} stopOpacity={0} />
          <Stop offset={0.92} stopColor={colors.card} stopOpacity={0.96} />
          <Stop offset={1} stopColor={colors.card} stopOpacity={1} />
        </LinearGradient>
        <ClipPath id="hd-window-clip">
          <Path d="M396 232V116a64 64 0 0 1 128 0v116z" />
        </ClipPath>
      </Defs>

      <Rect width={720} height={360} fill="url(#hd-bg)" />
      <Ellipse cx={610} cy={48} rx={165} ry={140} fill="url(#hd-glow-warm)" />
      <Ellipse cx={86} cy={52} rx={145} ry={125} fill="url(#hd-glow-peach)" />

      <G opacity={0.55} fill="#FFF8E7">
        <Circle cx={88} cy={150} r={3} />
        <Circle cx={642} cy={94} r={2.5} />
        <Circle cx={660} cy={182} r={3.5} />
        <Circle cx={72} cy={236} r={2} />
        <Path d="M112 88l1.6 4.4 4.4 1.6-4.4 1.6-1.6 4.4-1.6-4.4-4.4-1.6 4.4-1.6z" />
      </G>

      <Ellipse cx={372} cy={343} rx={272} ry={15} fill="#9A6534" opacity={0.18} />
      <Ellipse cx={372} cy={340} rx={232} ry={11} fill="#9A6534" opacity={0.12} />

      <Rect x={158} y={42} width={404} height={230} rx={30} fill="url(#hd-wall)" />
      <Path
        d="M158 72c0-17 13-30 30-30h10v230h-10c-17 0-30-13-30-30z"
        fill="#ECD4AE"
        opacity={0.5}
      />
      <Path
        d="M562 72c0-17-13-30-30-30h-10v230h10c17 0 30-13 30-30z"
        fill="#E5C596"
        opacity={0.45}
      />
      <Path
        d="M188 44h344"
        stroke="#FFF9EC"
        strokeWidth={5}
        strokeLinecap="round"
        opacity={0.8}
      />

      <G stroke="#D7AE79" strokeWidth={3.5} strokeLinecap="round" opacity={0.45}>
        <Path d="M190 78v170" />
        <Path d="M204 74v178" />
        <Path d="M218 72v182" />
        <Path d="M232 72v182" />
        <Path d="M246 74v178" />
      </G>

      <G>
        <G clipPath="url(#hd-window-clip)">
          <Rect x={396} y={50} width={128} height={184} fill="url(#hd-sky)" />
          <Circle cx={474} cy={126} r={34} fill="#FFE2A6" opacity={0.3} />
          <Circle cx={474} cy={126} r={23} fill="#FFE2A6" />
          <G fill="#FFF9EF" opacity={0.9}>
            <Ellipse cx={430} cy={138} rx={23} ry={9} />
            <Ellipse cx={447} cy={130} rx={17} ry={10} />
            <Ellipse cx={486} cy={172} rx={25} ry={8} opacity={0.65} />
          </G>
          <Path
            d="M396 202c26-26 50-14 68-28 20-16 40-6 60 10v46H396z"
            fill="#E8D1AA"
            opacity={0.85}
          />
          <Path
            d="M396 224c32-20 62-12 86-24 18-10 28-4 42 4v26H396z"
            fill="#C5D4B4"
            opacity={0.9}
          />
        </G>
        <Path
          d="M396 232V116a64 64 0 0 1 128 0v116z"
          fill="none"
          stroke="#FFF8EA"
          strokeWidth={8}
        />
        <Path d="M460 54v176M396 152h128" stroke="#FFF8EA" strokeWidth={5.5} />
        <Path
          d="M382 240h156"
          stroke="#D3AE7D"
          strokeWidth={7}
          strokeLinecap="round"
        />
        <Path
          d="M506 58c11 24 4 52 11 76 6 18 1 37 8 54l20-3V58z"
          fill="#FFF3DE"
          opacity={0.84}
        />
        <Path
          d="M518 64c5 24 0 46 6 66 4 18 0 36 6 50"
          fill="none"
          stroke="#E8D1AE"
          strokeWidth={2.5}
          opacity={0.8}
        />
      </G>

      <G transform="rotate(-1.2, 240, 104)">
        <Rect
          x={196}
          y={66}
          width={88}
          height={80}
          rx={12}
          fill="#FFFBF2"
          stroke="#E2C9A5"
          strokeWidth={2.5}
        />
        <G fill="none" strokeLinecap="round">
          <Path
            d="M212 92c11-8 23-8 34 0s23 8 34 0"
            stroke="#D9573F"
            strokeWidth={4}
          />
          <Path
            d="M212 106c11-8 23-8 34 0s23 8 34 0"
            stroke="#E3A154"
            strokeWidth={4}
            opacity={0.9}
          />
          <Path
            d="M212 120c11-8 23-8 34 0s23 8 34 0"
            stroke="#8FAE8E"
            strokeWidth={4}
            opacity={0.9}
          />
        </G>
        <Circle cx={268} cy={81} r={5} fill="#D9573F" />
      </G>

      <G>
        <Rect x={178} y={172} width={146} height={9} rx={4.5} fill="#D4A066" />
        <Rect x={190} y={142} width={13} height={30} rx={3} fill="#D9573F" />
        <Rect x={206} y={134} width={15} height={38} rx={3} fill="#7FA88B" />
        <Rect x={224} y={146} width={12} height={26} rx={3} fill="#7AB3E6" />
        <Rect x={240} y={138} width={16} height={34} rx={3} fill="#E6B46B" />
        <Rect
          x={259}
          y={148}
          width={11}
          height={24}
          rx={2.5}
          fill="#C88B7B"
          transform="rotate(8, 264, 160)"
        />
        <Rect x={292} y={153} width={22} height={19} rx={6} fill="#C87552" />
        <G fill="#86AB88">
          <Ellipse
            cx={301}
            cy={141}
            rx={9}
            ry={12}
            transform="rotate(-18, 301, 141)"
          />
          <Ellipse
            cx={311}
            cy={145}
            rx={8}
            ry={11}
            transform="rotate(24, 311, 145)"
          />
          <Ellipse
            cx={294}
            cy={147}
            rx={7}
            ry={10}
            transform="rotate(-38, 294, 147)"
          />
        </G>
      </G>

      <G>
        <Path d="M158 272h404l66 58H92z" fill="url(#hd-floor)" />
        <Path
          d="M92 330h536v8c0 6-5 10-11 10H103c-6 0-11-4-11-10z"
          fill="url(#hd-floor-edge)"
        />
        <G stroke="#B37A45" strokeWidth={2} opacity={0.26} strokeLinecap="round">
          <Path d="M210 272 126 330" />
          <Path d="M262 272 198 330" />
          <Path d="M314 272 286 330" />
          <Path d="M366 272 380 330" />
          <Path d="M418 272 470 330" />
          <Path d="M470 272 542 330" />
          <Path d="M522 272 602 330" />
          <Path d="M176 293h394" />
          <Path d="M138 313h456" />
        </G>
      </G>

      <Path
        d="M460 70 520 70 640 330 430 330z"
        fill="url(#hd-beam)"
        opacity={0.34}
      />

      <Ellipse cx={300} cy={306} rx={92} ry={27} fill="url(#hd-rug)" />
      <Ellipse
        cx={300}
        cy={306}
        rx={64}
        ry={18}
        fill="none"
        stroke="#F8F1E1"
        strokeWidth={2.5}
        opacity={0.85}
      />
      <Ellipse cx={300} cy={306} rx={38} ry={10} fill="#EBDCC2" opacity={0.5} />

      <G>
        <Ellipse cx={266} cy={324} rx={32} ry={8} fill="#7E532D" opacity={0.24} />
        <Path
          d="M247 296l-7 27M285 296l7 27M263 301l2 24"
          stroke="#AF7842"
          strokeWidth={5}
          strokeLinecap="round"
        />
        <Ellipse cx={266} cy={294} rx={35} ry={11} fill="#E7B575" />
        <Ellipse cx={266} cy={291} rx={35} ry={10} fill="#F3CB93" />
        <G transform="rotate(-8, 266, 286)">
          <Rect
            x={248}
            y={279}
            width={37}
            height={13}
            rx={3}
            fill="#FFFDF8"
            stroke="#E2D2BC"
          />
          <Path
            d="M253 284h21M253 288h14"
            stroke="#B8A58D"
            strokeWidth={1.5}
            strokeLinecap="round"
          />
        </G>
      </G>

      <G>
        <Ellipse cx={170} cy={326} rx={27} ry={7} fill="#7E532D" opacity={0.22} />
        <G stroke="#6F8C6C" strokeWidth={4} strokeLinecap="round" fill="none">
          <Path d="M168 298c-2-22-12-34-22-42" />
          <Path d="M174 298c4-24 16-34 28-40" />
          <Path d="M170 296c0-22 2-38 0-52" />
        </G>
        <G fill="#86AB88">
          <Ellipse
            cx={142}
            cy={248}
            rx={15}
            ry={10}
            transform="rotate(-34, 142, 248)"
          />
          <Ellipse
            cx={203}
            cy={251}
            rx={15}
            ry={10}
            transform="rotate(32, 203, 251)"
          />
          <Ellipse
            cx={166}
            cy={234}
            rx={14}
            ry={11}
            transform="rotate(-6, 166, 234)"
            fill="#9DBE98"
          />
          <Ellipse
            cx={154}
            cy={268}
            rx={13}
            ry={9}
            transform="rotate(-48, 154, 268)"
            fill="#7C9F80"
          />
          <Ellipse
            cx={190}
            cy={271}
            rx={14}
            ry={9}
            transform="rotate(44, 190, 271)"
            fill="#7C9F80"
          />
        </G>
        <Path
          d="M151 292h38l-6 31c-.6 4-4 7-8 7h-10c-4 0-7.4-3-8-7z"
          fill="url(#hd-pot)"
        />
        <Rect x={148} y={288} width={44} height={10} rx={5} fill="#D78B64" />
      </G>

      <G>
        <Rect
          x={462}
          y={300}
          width={44}
          height={11}
          rx={4}
          fill="#D9573F"
          transform="rotate(-3, 484, 305)"
        />
        <Rect x={466} y={290} width={38} height={10} rx={4} fill="#7AB3E6" />
        <Rect x={470} y={281} width={34} height={9} rx={3} fill="#E5B263" />
      </G>

      <G>
        <Ellipse cx={552} cy={326} rx={28} ry={7} fill="#7E532D" opacity={0.24} />
        <Circle cx={552} cy={214} r={86} fill="url(#hd-lamp-glow)" opacity={0.72} />
        <Path
          d="M552 324c0-62 0-108-2-138"
          stroke="#AF7842"
          strokeWidth={5}
          fill="none"
          strokeLinecap="round"
        />
        <Ellipse cx={552} cy={324} rx={22} ry={6} fill="#9F6C3F" />
        <Path d="M524 190l18-34h20l18 34z" fill="url(#hd-shade)" />
        <Ellipse cx={552} cy={190} rx={26} ry={6.5} fill="#F4B277" />
        <Ellipse cx={552} cy={192} rx={13} ry={4} fill="#FFF1CE" opacity={0.92} />
      </G>

      <G>
        <Ellipse cx={390} cy={326} rx={34} ry={9} fill="#7E532D" opacity={0.26} />
        <Ellipse cx={390} cy={323} rx={26} ry={7} fill="#A97443" />
        <Ellipse cx={390} cy={320} rx={24} ry={6} fill="#C08A55" />
        <Path
          d="M390 318c0-22 2-44 0-64"
          stroke="#9A6A40"
          strokeWidth={5}
          strokeLinecap="round"
          fill="none"
        />
        <Path
          d="M376 248c0-14 28-14 28 0"
          stroke="#9A6A40"
          strokeWidth={5}
          strokeLinecap="round"
          fill="none"
        />
        <Rect
          x={375}
          y={208}
          width={30}
          height={44}
          rx={15}
          fill="url(#hd-brass)"
          stroke="#9E6836"
          strokeWidth={2}
        />
        <G stroke="#8A5A2E" strokeWidth={1.6} opacity={0.55}>
          <Path d="M379 220h22M378 227h24M378 234h24M379 241h22" />
        </G>
        <Rect
          x={379}
          y={210}
          width={8}
          height={40}
          rx={4}
          fill="#FFF2D8"
          opacity={0.35}
        />
      </G>

      <G transform="translate(310, 64) rotate(-3)">
        <Rect x={0} y={6} width={72} height={46} rx={23} fill="#8A5A2F" opacity={0.12} />
        <Rect width={72} height={46} rx={23} fill="#FFFDF7" opacity={0.97} />
        <Path d="M22 44l-6 13 18-11z" fill="#FFFDF7" opacity={0.97} />
        <Circle cx={24} cy={23} r={4} fill="#D9573F" />
        <Circle cx={36} cy={23} r={4} fill="#E39A52" />
        <Circle cx={48} cy={23} r={4} fill="#7FA88B" />
      </G>
      <G transform="translate(410, 48) rotate(5)">
        <Rect x={0} y={5} width={48} height={32} rx={16} fill="#8A5A2F" opacity={0.12} />
        <Rect width={48} height={32} rx={16} fill="#FFE7D2" opacity={0.96} />
        <Path d="M34 30l8 10-18-8z" fill="#FFE7D2" opacity={0.96} />
        <Path
          d="M24 8.5l2.2 4.7 5.1.7-3.7 3.6.9 5.1-4.5-2.4-4.5 2.4.9-5.1-3.7-3.6 5.1-.7z"
          fill="#D9573F"
          opacity={0.88}
        />
      </G>

      <G fill="#FFF6E4">
        <Circle cx={332} cy={140} r={2} opacity={0.7} />
        <Circle cx={356} cy={116} r={1.5} opacity={0.5} />
        <Circle cx={392} cy={168} r={2.2} opacity={0.55} />
        <Circle cx={428} cy={120} r={1.6} opacity={0.65} />
        <Circle cx={482} cy={140} r={2} opacity={0.5} />
        <Circle cx={580} cy={120} r={1.8} opacity={0.5} />
        <Circle cx={226} cy={120} r={2} opacity={0.45} />
        <Circle cx={120} cy={120} r={1.6} opacity={0.5} />
      </G>

      {dusk ? <Rect width={720} height={360} fill="url(#hd-dusk)" /> : null}
      {colors.isDark ? (
        <Rect width={720} height={360} fill="#0D0A08" opacity={0.16} />
      ) : null}
      <Rect x={0} y={286} width={720} height={74} fill="url(#hd-mist)" />
    </Svg>
  );
}

/** 首页顶部两角的暖色光晕，替代 mockup 里的 CSS radial-gradient。 */
export function HomeBackdrop({ colors }: { colors: CozyPalette }) {
  const { width } = useWindowDimensions();
  const glowRadius = Math.max(width * 0.92, 320);
  const skyRadius = Math.max(width * 0.82, 300);
  return (
    <View pointerEvents="none" style={StyleSheet.absoluteFill}>
      <Svg width="100%" height="100%">
        <Defs>
          <RadialGradient
            id="hb-peach"
            cx={width * 0.08}
            cy={0}
            r={glowRadius}
            gradientUnits="userSpaceOnUse"
          >
            <Stop offset={0} stopColor={colors.glowPeach} stopOpacity={0.72} />
            <Stop offset={1} stopColor={colors.glowPeach} stopOpacity={0} />
          </RadialGradient>
          <RadialGradient
            id="hb-sky"
            cx={width}
            cy={width * 0.12}
            r={skyRadius}
            gradientUnits="userSpaceOnUse"
          >
            <Stop offset={0} stopColor={colors.glowSky} stopOpacity={0.66} />
            <Stop offset={1} stopColor={colors.glowSky} stopOpacity={0} />
          </RadialGradient>
        </Defs>
        <Rect x={0} y={0} width="100%" height="100%" fill={colors.paper} />
        <Rect x={0} y={0} width="100%" height="100%" fill="url(#hb-peach)" />
        <Rect x={0} y={0} width="100%" height="100%" fill="url(#hb-sky)" />
      </Svg>
    </View>
  );
}

/** 列表滚动到 Tab 栏下方时的柔和淡出，避免内容直接撞在胶囊底栏上。 */
export function HomeBottomFade({ color }: { color: string }) {
  return (
    <View pointerEvents="none" style={styles.bottomFade}>
      <Svg width="100%" height="100%">
        <Defs>
          <LinearGradient id="hf-bottom" x1={0} y1={0} x2={0} y2={1}>
            <Stop offset={0} stopColor={color} stopOpacity={0} />
            <Stop offset={0.72} stopColor={color} stopOpacity={0.86} />
            <Stop offset={1} stopColor={color} stopOpacity={1} />
          </LinearGradient>
        </Defs>
        <Rect x={0} y={0} width="100%" height="100%" fill="url(#hf-bottom)" />
      </Svg>
    </View>
  );
}

const styles = StyleSheet.create({
  bottomFade: {
    position: 'absolute',
    left: 0,
    right: 0,
    bottom: 0,
    height: 96,
    zIndex: 4,
  },
});
