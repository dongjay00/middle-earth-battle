// Shared building blocks for the non-battle screens, built for depth like the web version:
// a parchment sheet with burnt edges, a gilt inner rule and metal corner brackets lying on the oak table;
// gold-leaf and tooled-leather buttons with bevels; recessed segmented choices; engraved headings.
import { memo, useState } from 'react';
import {
  Image, ImageBackground, Modal, Pressable, StyleSheet, Text, View, useWindowDimensions,
  type ImageSourcePropType, type StyleProp, type ViewStyle, type TextStyle,
} from 'react-native';
import { LinearGradient } from 'expo-linear-gradient';
import { useSafeAreaInsets } from 'react-native-safe-area-context';
import { Canvas, Group, LinearGradient as SkLinear, Paragraph, Path, Shadow, Skia, vec } from '@shopify/react-native-skia';
import { goldParagraph, Txt } from '../gfx/text';
import { CardSprite } from '../gfx/CardSprite';
import { sfx } from '../game/sound';

export const C = {
  ink: '#2a1c0c', ink2: '#5b4322', gold: '#f3d98b', gold2: '#c9a24a', brown: '#6b4612', dark: '#1d1206', parch: '#ead9b3',
};
export const F = { r: 'Myeongjo', b: 'Myeongjo-Bold', x: 'Myeongjo-ExtraBold', latin: 'Cinzel' };
/** Old-gold metal, top-lit (same stops as the web's mt-legend). */
export const GOLD = ['#fff6cf', '#f0cf72', '#c38f2c', '#e9c46a', '#8a5a14'] as const;
const GOLD_AT = [0, 0.25, 0.55, 0.7, 1] as const;

const MAT = require('../../assets/tex/mat.jpg');
const TABLE = require('../../assets/tex/table.jpg');
const LEATHER = require('../../assets/tex/leather.jpg');

/** A background picture sized to the window itself (absoluteFill can lag behind the landscape rotation). */
export function Backdrop({ source, blur, shade }: { source: ImageSourcePropType; blur?: number; shade?: string }) {
  const { width, height } = useWindowDimensions();
  return (
    <>
      <Image source={source} style={{ position: 'absolute', left: 0, top: 0, width, height }} resizeMode="cover" blurRadius={blur} />
      {shade && <View style={{ position: 'absolute', left: 0, top: 0, width, height, backgroundColor: shade }} />}
    </>
  );
}

/** Gilt L-brackets at the four corners of a box, drawn with a metal gradient and a cast shadow. */
export function Corners({ w, h, size = 26, inset = 4 }: { w: number; h: number; size?: number; inset?: number }) {
  if (!w || !h) return null;
  const s = size;
  const one = Skia.Path.MakeFromSVGString(`M0 ${s}V5Q0 0 5 0H${s}L${s - 5} 5H8Q5 5 5 8V${s - 5}Z`)!;
  const at = [[inset, inset, 1, 1], [w - inset, inset, -1, 1], [inset, h - inset, 1, -1], [w - inset, h - inset, -1, -1]];
  return (
    <Canvas style={[StyleSheet.absoluteFill, { width: w, height: h }]} pointerEvents="none">
      {at.map(([x, y, sx, sy], i) => (
        <Group key={i} transform={[{ translateX: x }, { translateY: y }, { scaleX: sx }, { scaleY: sy }]}>
          <Path path={one}>
            <SkLinear start={vec(0, 0)} end={vec(s, s)} colors={[...GOLD]} positions={[...GOLD_AT]} />
            <Shadow dx={1.5 * sx} dy={2 * sy} blur={2} color="#000a" />
          </Path>
          <Path path={one} color="#2a1606" style="stroke" strokeWidth={0.8} />
        </Group>
      ))}
    </Canvas>
  );
}

/** A heading in gold leaf (Skia), with an outline and a soft cast shadow. */
export function GoldTitle({ text, size, width, height, letterSpacing = 0 }: { text: string; size: number; width: number; height: number; letterSpacing?: number }) {
  const p = goldParagraph(text, size, width, letterSpacing);
  if (!p) return <View style={{ width, height }} />;
  const y = (height - p.getHeight()) / 2;
  return (
    <Canvas style={{ width, height }}>
      <Group opacity={0.7}>
        <Txt x={0} y={y + 3} text={text} size={size} width={width} weight={800} color="#000000" letterSpacing={letterSpacing} />
      </Group>
      <Txt x={0} y={y} text={text} size={size} width={width} weight={800} color="#2a1606" letterSpacing={letterSpacing} stroke={{ color: '#2a1606', width: size * 0.09 }} />
      <Paragraph paragraph={p} x={0} y={y} width={width} />
    </Canvas>
  );
}

/** A parchment sheet lying on the oak table, inset from the screen edges by the safe area. */
export function Page({ children }: { children: React.ReactNode }) {
  const ins = useSafeAreaInsets();
  const [box, setBox] = useState({ w: 0, h: 0 });
  return (
    <View style={styles.fill}>
      <Backdrop source={TABLE} />
      <View style={[styles.sheetShadow, { left: Math.max(ins.left, 10), right: Math.max(ins.right, 10) }]}
        onLayout={(e) => setBox({ w: e.nativeEvent.layout.width, h: e.nativeEvent.layout.height })}>
        <View style={styles.sheet}>
          <Image source={MAT} style={StyleSheet.absoluteFill} resizeMode="stretch" />
          {/* burnt, darker edges and a soft top light */}
          <LinearGradient colors={['#5a3a1455', '#0000', '#0000', '#4a2a0c66']} locations={[0, 0.12, 0.85, 1]} style={StyleSheet.absoluteFill} pointerEvents="none" />
          <LinearGradient colors={['#4a2a0c55', '#0000', '#0000', '#4a2a0c55']} locations={[0, 0.06, 0.94, 1]} start={{ x: 0, y: 0 }} end={{ x: 1, y: 0 }} style={StyleSheet.absoluteFill} pointerEvents="none" />
          <View style={styles.sheetRule} pointerEvents="none" />
          {children}
        </View>
        <Corners w={box.w} h={box.h} />
      </View>
    </View>
  );
}

export function Header({ title, sub, onBack, right }: { title: string; sub?: string; onBack: () => void; right?: React.ReactNode }) {
  return (
    <View style={styles.header}>
      <Btn label="‹ 돌아가기" small onPress={onBack} />
      <View>
        <Text style={styles.h1}>{title}</Text>
        <View style={styles.h1rule}><LinearGradient colors={['#6b4612', '#6b461200']} start={{ x: 0, y: 0 }} end={{ x: 1, y: 0 }} style={{ height: 1, flex: 1 }} /></View>
      </View>
      {sub ? <Text style={styles.h1sub} numberOfLines={1}>{sub}</Text> : null}
      <View style={{ marginLeft: 'auto' }}>{right}</View>
    </View>
  );
}

/** Recessed groove of choices; the chosen one is a raised enamel plate with gold lettering. */
export function Seg<T extends string | number>({ items, value, onChange, small, wrap }: {
  items: { v: T; label: string }[]; value: T; onChange: (v: T) => void; small?: boolean; wrap?: boolean;
}) {
  return (
    <View style={[styles.seg, wrap && { flexWrap: 'wrap' }]}>
      {items.map((it, i) => {
        const on = value === it.v;
        return (
          <Pressable key={String(it.v)} onPress={() => { sfx('click', 0.7); onChange(it.v); }}
            style={[styles.segBtn, small && styles.segSmall, i < items.length - 1 && !on && styles.segDivider]}>
            {on && <LinearGradient colors={['#6a4620', '#3a2410', '#24160a']} style={[StyleSheet.absoluteFill, styles.segOn]} />}
            <Text style={[styles.segText, small && { fontSize: 11.5 }, on && styles.segTextOn]}>{it.label}</Text>
          </Pressable>
        );
      })}
    </View>
  );
}

/** Buttons: gold leaf (primary), tooled leather (dark), or a raised parchment tab (default). */
export function Btn({ label, onPress, primary, dark, small, style, textStyle, disabled }: {
  label: string; onPress: () => void; primary?: boolean; dark?: boolean; small?: boolean;
  style?: StyleProp<ViewStyle>; textStyle?: StyleProp<TextStyle>; disabled?: boolean;
}) {
  return (
    <Pressable disabled={disabled} onPress={() => { sfx('click'); onPress(); }}
      style={({ pressed }) => [
        primary ? styles.goldBtn : dark ? styles.leatherBtn : styles.tabBtn,
        small && styles.btnSmall,
        pressed && (primary ? styles.goldPressed : styles.pressed),
        disabled && { opacity: 0.45 },
        style,
      ]}>
      {primary && <LinearGradient colors={[...GOLD]} locations={[...GOLD_AT]} style={[StyleSheet.absoluteFill, { borderRadius: 4 }]} />}
      {primary && <View style={styles.goldShine} pointerEvents="none" />}
      {dark && <ImageBackground source={LEATHER} style={[StyleSheet.absoluteFill, { borderRadius: 4, overflow: 'hidden' }]} imageStyle={{ opacity: 0.9 }}>
        <LinearGradient colors={['#ffffff14', '#0000', '#0009']} style={StyleSheet.absoluteFill} />
      </ImageBackground>}
      {!primary && !dark && <LinearGradient colors={['#fbf1d8', '#ead7a8', '#d8bf88']} style={[StyleSheet.absoluteFill, { borderRadius: 4 }]} />}
      {dark && <View style={styles.leatherRim} pointerEvents="none" />}
      <Text style={[primary ? styles.goldText : dark ? styles.leatherText : styles.tabText, small && { fontSize: 12 }, textStyle]}>{label}</Text>
    </Pressable>
  );
}

/** A recessed area on the parchment (lists, side bars). */
export function Panel({ children, style }: { children: React.ReactNode; style?: StyleProp<ViewStyle> }) {
  return <View style={[styles.panel, style]}>{children}</View>;
}

export const Label = ({ children }: { children: React.ReactNode }) => (
  <View style={styles.labelRow}>
    <Text style={styles.label}>{children}</Text>
    <LinearGradient colors={['#6b461299', '#6b461200']} start={{ x: 0, y: 0 }} end={{ x: 1, y: 0 }} style={{ height: 1, flex: 1, marginLeft: 8 }} />
  </View>
);

const PADU = 6; // card units of margin so ribbon tails and gems are not clipped
/** A card drawn with Skia at `width` points wide. */
export const CardThumb = memo(function CardThumb({ cardId, width, dim }: { cardId: string; width: number; dim?: boolean }) {
  const s = width / (150 + PADU * 2);
  return (
    <Canvas style={{ width, height: (210 + PADU * 2) * s }}>
      <Group transform={[{ scale: s }, { translateX: PADU }, { translateY: PADU }]}>
        <CardSprite cardId={cardId} dim={dim} shadow={false} bake={false} />
      </Group>
    </Canvas>
  );
});

/** Tap-anywhere-to-close viewer for one card, with optional actions underneath. */
export function CardModal({ cardId, onClose, children }: { cardId: string | null; onClose: () => void; children?: React.ReactNode }) {
  return (
    <Modal visible={!!cardId} transparent animationType="fade" supportedOrientations={['landscape']} onRequestClose={onClose}>
      <Pressable style={styles.modal} onPress={onClose}>
        {cardId && <View style={styles.modalCard}><CardThumb cardId={cardId} width={230} /></View>}
        {children}
        <Text style={styles.modalHint}>아무 곳이나 누르면 닫힙니다</Text>
      </Pressable>
    </Modal>
  );
}

const engraved = { textShadowColor: '#fff8e6', textShadowOffset: { width: 0, height: 1 }, textShadowRadius: 0 };
export const styles = StyleSheet.create({
  fill: { flex: 1, backgroundColor: '#0d0906' },
  sheetShadow: { position: 'absolute', top: 8, bottom: 8, borderRadius: 6, boxShadow: '0 16px 34px #000000e6, 0 3px 6px #000000aa' },
  sheet: { flex: 1, borderRadius: 6, overflow: 'hidden', backgroundColor: C.parch, borderWidth: 2, borderColor: '#2a1606' },
  sheetRule: { position: 'absolute', left: 5, right: 5, top: 5, bottom: 5, borderRadius: 4, borderWidth: 1, borderColor: '#8a5a1c66' },
  header: { flexDirection: 'row', alignItems: 'center', gap: 14, paddingHorizontal: 22, paddingTop: 12, paddingBottom: 6 },
  h1: { fontFamily: F.x, fontSize: 22, color: C.ink, letterSpacing: 3, ...engraved },
  h1rule: { flexDirection: 'row', marginTop: 1 },
  h1sub: { fontFamily: F.r, fontSize: 11, color: C.ink2, flexShrink: 1 },
  seg: { flexDirection: 'row', borderWidth: 1, borderColor: '#6b4612aa', borderRadius: 5, overflow: 'hidden', backgroundColor: '#5a3a1418', alignSelf: 'flex-start',
    boxShadow: 'inset 0 2px 4px #00000040, 0 1px 0 #fff8e6aa' },
  segBtn: { paddingHorizontal: 12, paddingVertical: 7, justifyContent: 'center' },
  segSmall: { paddingHorizontal: 9, paddingVertical: 6 },
  segDivider: { borderRightWidth: 1, borderRightColor: '#6b461240' },
  segOn: { borderRadius: 3, boxShadow: '0 1px 3px #000a, inset 0 1px 0 #ffffff30' },
  segText: { fontFamily: F.b, fontSize: 12.5, color: C.ink },
  segTextOn: { color: C.gold, textShadowColor: '#000', textShadowOffset: { width: 0, height: 1 }, textShadowRadius: 1 },
  labelRow: { flexDirection: 'row', alignItems: 'center', marginBottom: 6, marginTop: 10 },
  label: { fontFamily: F.x, fontSize: 12.5, color: C.ink2, letterSpacing: 2, ...engraved },
  goldBtn: { paddingHorizontal: 26, paddingVertical: 11, borderRadius: 5, borderWidth: 1.5, borderColor: '#2a1606', alignItems: 'center', justifyContent: 'center',
    boxShadow: '0 3px 0 #3a2008, 0 7px 14px #000000a0, inset 0 -2px 3px #5a340888' },
  goldPressed: { transform: [{ translateY: 2 }], boxShadow: '0 1px 0 #3a2008, 0 3px 6px #00000080, inset 0 2px 4px #5a340888' },
  goldShine: { position: 'absolute', left: 5, right: 5, top: 2, height: '38%', borderRadius: 3, backgroundColor: '#ffffff40' },
  goldText: { fontFamily: F.x, fontSize: 16, color: '#2a1606', letterSpacing: 4, textShadowColor: '#fff4c8', textShadowOffset: { width: 0, height: 1 }, textShadowRadius: 0 },
  leatherBtn: { paddingHorizontal: 18, paddingVertical: 10, borderRadius: 5, borderWidth: 1, borderColor: '#c9a24aaa', alignItems: 'center', justifyContent: 'center', backgroundColor: '#2a1408',
    boxShadow: '0 4px 10px #000000c0, inset 0 1px 0 #ffffff22' },
  leatherRim: { position: 'absolute', left: 3, right: 3, top: 3, bottom: 3, borderRadius: 3, borderWidth: 1, borderColor: '#c9a24a40' },
  leatherText: { fontFamily: F.x, fontSize: 14, color: C.gold, letterSpacing: 2, textShadowColor: '#000', textShadowOffset: { width: 0, height: 1 }, textShadowRadius: 2 },
  tabBtn: { paddingHorizontal: 14, paddingVertical: 8, borderRadius: 5, borderWidth: 1, borderColor: '#6b4612', alignItems: 'center', justifyContent: 'center',
    boxShadow: '0 2px 0 #6b461288, 0 3px 6px #00000040, inset 0 1px 0 #ffffffaa' },
  tabText: { fontFamily: F.b, fontSize: 12.5, color: C.ink, ...engraved },
  btnSmall: { paddingHorizontal: 11, paddingVertical: 6 },
  pressed: { transform: [{ translateY: 1.5 }], boxShadow: 'inset 0 2px 5px #00000066' },
  panel: { backgroundColor: '#5a3a1414', borderWidth: 1, borderColor: '#6b461255', borderRadius: 6,
    boxShadow: 'inset 0 2px 6px #00000033, 0 1px 0 #fff8e6aa' },
  modal: { flex: 1, backgroundColor: '#000000d9', alignItems: 'center', justifyContent: 'center', gap: 12 },
  modalCard: { boxShadow: '0 14px 30px #000' },
  modalHint: { fontFamily: F.r, fontSize: 11, color: '#c9b48a' },
});
