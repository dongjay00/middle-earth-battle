// Shared building blocks for the non-battle screens: parchment page, header, segmented choices, buttons,
// card thumbnails (a small Skia canvas each) and a full-screen card viewer.
import { memo } from 'react';
import { Image, Modal, Pressable, StyleSheet, Text, View, useWindowDimensions, type ImageSourcePropType, type StyleProp, type ViewStyle } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';
import { Canvas, Group } from '@shopify/react-native-skia';
import { CardSprite } from '../gfx/CardSprite';
import { sfx } from '../game/sound';

export const C = {
  ink: '#2a1c0c', ink2: '#5b4322', gold: '#f3d98b', gold2: '#c9a24a', brown: '#6b4612', dark: '#1d1206', parch: '#ead9b3',
};
export const F = { r: 'Myeongjo', b: 'Myeongjo-Bold', x: 'Myeongjo-ExtraBold', latin: 'Cinzel' };

const MAT = require('../../assets/tex/mat.jpg');
const TABLE = require('../../assets/tex/table.jpg');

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

/** A parchment sheet lying on the oak table, inset from the screen edges by the safe area. */
export function Page({ children, dark }: { children: React.ReactNode; dark?: boolean }) {
  const ins = useSafeAreaInsets();
  return (
    <View style={styles.fill}>
      <Backdrop source={TABLE} />
      <View style={[styles.sheet, { left: Math.max(ins.left, 10), right: Math.max(ins.right, 10) }, dark && styles.sheetDark]}>
        {!dark && <Image source={MAT} style={StyleSheet.absoluteFill} resizeMode="stretch" />}
        {children}
      </View>
    </View>
  );
}

export function Header({ title, sub, onBack, right }: { title: string; sub?: string; onBack: () => void; right?: React.ReactNode }) {
  return (
    <View style={styles.header}>
      <Pressable onPress={() => { sfx('click'); onBack(); }} style={styles.back} hitSlop={8}><Text style={styles.backText}>‹ 돌아가기</Text></Pressable>
      <Text style={styles.h1}>{title}</Text>
      {sub ? <Text style={styles.h1sub} numberOfLines={1}>{sub}</Text> : null}
      <View style={{ marginLeft: 'auto' }}>{right}</View>
    </View>
  );
}

export function Seg<T extends string | number>({ items, value, onChange, small, wrap }: {
  items: { v: T; label: string }[]; value: T; onChange: (v: T) => void; small?: boolean; wrap?: boolean;
}) {
  return (
    <View style={[styles.seg, wrap && { flexWrap: 'wrap' }]}>
      {items.map((it, i) => (
        <Pressable key={String(it.v)} onPress={() => { sfx('click', 0.7); onChange(it.v); }}
          style={[styles.segBtn, small && styles.segSmall, i < items.length - 1 && styles.segDivider, value === it.v && styles.segOn]}>
          <Text style={[styles.segText, small && { fontSize: 11 }, value === it.v && styles.segTextOn]}>{it.label}</Text>
        </Pressable>
      ))}
    </View>
  );
}

export function Btn({ label, onPress, primary, style, disabled }: { label: string; onPress: () => void; primary?: boolean; style?: StyleProp<ViewStyle>; disabled?: boolean }) {
  return (
    <Pressable disabled={disabled} onPress={() => { sfx('click'); onPress(); }}
      style={({ pressed }) => [primary ? styles.primary : styles.ghost, disabled && { opacity: 0.45 }, pressed && { transform: [{ scale: 0.97 }] }, style]}>
      <Text style={primary ? styles.primaryText : styles.ghostText}>{label}</Text>
    </Pressable>
  );
}

export const Label = ({ children }: { children: React.ReactNode }) => <Text style={styles.label}>{children}</Text>;

const PADU = 6; // card units of margin so ribbon tails and gems are not clipped
/** A card drawn with Skia at `width` points wide. */
export const CardThumb = memo(function CardThumb({ cardId, width, dim }: { cardId: string; width: number; dim?: boolean }) {
  const s = width / (150 + PADU * 2);
  return (
    <Canvas style={{ width, height: (210 + PADU * 2) * s }}>
      <Group transform={[{ scale: s }, { translateX: PADU }, { translateY: PADU }]}>
        <CardSprite cardId={cardId} dim={dim} shadow={false} />
      </Group>
    </Canvas>
  );
});

/** Tap-anywhere-to-close viewer for one card, with optional actions underneath. */
export function CardModal({ cardId, onClose, children }: { cardId: string | null; onClose: () => void; children?: React.ReactNode }) {
  return (
    <Modal visible={!!cardId} transparent animationType="fade" supportedOrientations={['landscape']} onRequestClose={onClose}>
      <Pressable style={styles.modal} onPress={onClose}>
        {cardId && <CardThumb cardId={cardId} width={230} />}
        {children}
        <Text style={styles.modalHint}>아무 곳이나 누르면 닫힙니다</Text>
      </Pressable>
    </Modal>
  );
}

export const styles = StyleSheet.create({
  fill: { flex: 1, backgroundColor: '#0d0906' },
  sheet: { position: 'absolute', top: 8, bottom: 8, borderRadius: 6, overflow: 'hidden', backgroundColor: C.parch,
    borderWidth: 2, borderColor: '#2a1606', shadowColor: '#000', shadowOpacity: 0.7, shadowRadius: 14, elevation: 10 },
  sheetDark: { backgroundColor: '#140d07', borderColor: '#6b4612' },
  header: { flexDirection: 'row', alignItems: 'center', gap: 12, paddingHorizontal: 18, paddingTop: 10, paddingBottom: 6 },
  back: { borderWidth: 1, borderColor: C.brown, paddingHorizontal: 10, paddingVertical: 5, borderRadius: 3, backgroundColor: '#0001' },
  backText: { fontFamily: F.b, color: '#3b2a12', fontSize: 12 },
  h1: { fontFamily: F.x, fontSize: 22, color: C.ink, letterSpacing: 3 },
  h1sub: { fontFamily: F.r, fontSize: 11, color: C.ink2, flexShrink: 1 },
  seg: { flexDirection: 'row', borderWidth: 1, borderColor: C.brown, borderRadius: 4, overflow: 'hidden', backgroundColor: '#0001', alignSelf: 'flex-start' },
  segBtn: { paddingHorizontal: 12, paddingVertical: 7 },
  segSmall: { paddingHorizontal: 8, paddingVertical: 5 },
  segDivider: { borderRightWidth: 1, borderRightColor: '#6b461255' },
  segOn: { backgroundColor: '#3a2410' },
  segText: { fontFamily: F.b, fontSize: 12.5, color: C.ink },
  segTextOn: { color: C.gold },
  label: { fontFamily: F.x, fontSize: 12.5, color: C.ink2, letterSpacing: 2, marginBottom: 5, marginTop: 8 },
  primary: { paddingHorizontal: 26, paddingVertical: 11, borderRadius: 4, backgroundColor: '#d9ad4a', borderWidth: 2, borderColor: '#2a1606', alignItems: 'center' },
  primaryText: { fontFamily: F.x, fontSize: 16, color: '#2a1606', letterSpacing: 4 },
  ghost: { paddingHorizontal: 14, paddingVertical: 8, borderRadius: 4, borderWidth: 1, borderColor: C.brown, backgroundColor: '#0001', alignItems: 'center' },
  ghostText: { fontFamily: F.b, fontSize: 12.5, color: C.ink },
  modal: { flex: 1, backgroundColor: '#000c', alignItems: 'center', justifyContent: 'center', gap: 10 },
  modalHint: { fontFamily: F.r, fontSize: 11, color: '#c9b48a' },
});
