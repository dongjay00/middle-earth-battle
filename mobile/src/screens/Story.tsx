// Story mode: the map of Middle-earth with 15 chapter seals, and the visual-novel style dialogue scenes.
import { useEffect, useMemo, useRef, useState } from 'react';
import { Animated, Image, ImageBackground, Pressable, StyleSheet, Text, View, useWindowDimensions } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';
import { Canvas, DashPathEffect, Path, Skia } from '@shopify/react-native-skia';
import { CARDS, CHAPTERS, HEROES, hero, isMono, type Chapter, type Line } from '../game/shared';
import { ART } from '../assets/registry';
import { useData } from '../game/storage';
import { sfx } from '../game/sound';
import { LinearGradient } from 'expo-linear-gradient';
import { Backdrop, Btn, C, Corners, F } from './ui';
const LEATHER = require('../../assets/tex/leather.jpg');
const MAT = require('../../assets/tex/mat.jpg');

export function StoryMap({ onBack, onPick }: { onBack: () => void; onPick: (c: Chapter) => void }) {
  const { width, height } = useWindowDimensions();
  const ins = useSafeAreaInsets();
  const { progress } = useData();
  const [sel, setSel] = useState<Chapter | null>(null);
  const [panelH, setPanelH] = useState(0);
  // the map keeps its 16:9 shape: as tall as the screen on phones, as wide as the screen on tablets
  const mw = Math.min(width, height * 16 / 9), mh = mw * 9 / 16;
  const ox = (width - mw) / 2, oy = (height - mh) / 2;
  const at = (c: Chapter) => ({ x: (c.map.x / 100) * mw, y: (c.map.y / 100) * mh });
  const unlocked = (i: number) => i === 0 || progress.cleared.includes(CHAPTERS[i - 1].id);
  const legs = useMemo(() => {
    const done = Skia.PathBuilder.Make(), todo = Skia.PathBuilder.Make();
    CHAPTERS.forEach((c, i) => {
      const prev = CHAPTERS[i - 1];
      if (!prev || prev.book !== c.book) return;
      const a = at(prev), b = at(c);
      (progress.cleared.includes(c.id) ? done : todo).moveTo(a.x, a.y).lineTo(b.x, b.y);
    });
    return { done: done.detach(), todo: todo.detach() };
  }, [mw, progress.cleared.join()]);
  const fade = useRef(new Animated.Value(0)).current;
  useEffect(() => { Animated.timing(fade, { toValue: 1, duration: 600, useNativeDriver: true }).start(); }, []);

  return (
    <View style={st.fill}>
      <Animated.View style={{ position: 'absolute', left: ox, top: oy, width: mw, height: mh, opacity: fade }}>
        <Image source={ART.map_world} style={{ width: mw, height: mh }} />
        <Canvas style={StyleSheet.absoluteFill} pointerEvents="none">
          <Path path={legs.todo} color="#5a3a14" style="stroke" strokeWidth={2} opacity={0.5}><DashPathEffect intervals={[5, 6]} /></Path>
          <Path path={legs.done} color="#8e1b17" style="stroke" strokeWidth={2.6} opacity={0.85}><DashPathEffect intervals={[7, 4]} /></Path>
        </Canvas>
        {CHAPTERS.map((c, i) => {
          const p = at(c);
          const done = progress.cleared.includes(c.id);
          const open = unlocked(i);
          const on = sel?.id === c.id;
          return (
            <Pressable key={c.id} hitSlop={8} onPress={() => { if (open) { sfx('page'); setSel(c); } }}
              style={[st.node, { left: p.x - 15, top: p.y - 15 }]}>
              <View style={[st.seal, done && st.sealDone, !open && st.sealLocked, on && st.sealOn]}>
                <View style={st.sealRing} />
                <Text style={[st.sealText, !open && { color: '#9a8a70' }]}>{done ? '✓' : open ? c.num : '·'}</Text>
              </View>
              {(open || done) && <View style={st.labelWrap} pointerEvents="none"><Text style={st.nodeLabel} numberOfLines={1}>{c.title}</Text></View>}
            </Pressable>
          );
        })}
      </Animated.View>
      <View style={[st.top, { left: Math.max(ins.left, 12) }]}>
        <Btn label="‹ 돌아가기" small onPress={onBack} />
        <Text style={st.title}>스토리</Text>
        <Text style={st.sub}>{progress.cleared.length}/{CHAPTERS.length}장 · 뜻밖의 여정에서 반지의 귀환까지</Text>
      </View>
      {sel && (
        <View style={[st.panel, { right: Math.max(ins.right, 12) }]} onLayout={(e) => setPanelH(e.nativeEvent.layout.height)}>
          <Image source={MAT} style={[StyleSheet.absoluteFill, { borderRadius: 4 }]} resizeMode="stretch" />
          <LinearGradient colors={['#5a3a1433', '#0000', '#4a2a0c55']} style={[StyleSheet.absoluteFill, { borderRadius: 4 }]} pointerEvents="none" />
          <View style={st.panelRule} pointerEvents="none" />
          <Corners w={250} h={panelH} size={20} inset={3} />
          <Image source={ART[sel.art]} style={[st.panelArt, isMono(sel.art) && { tintColor: undefined }]} />
          <Text style={st.book}>『{sel.book}』 제{sel.num}장</Text>
          <Text style={st.ptitle}>{sel.title}</Text>
          <Text style={st.place}>{sel.place}</Text>
          <View style={st.vs}>
            <Text style={st.vsName}>{hero(sel.setup.heroes[0]).name}</Text>
            <Text style={st.vsX}>VS</Text>
            <Text style={st.vsName}>{hero(sel.setup.heroes[1]).name}</Text>
          </View>
          <Text style={st.goal}>{sel.goal}</Text>
          <View style={st.btns}>
            <Btn label="닫기" onPress={() => setSel(null)} />
            <Btn label="여정 시작" primary onPress={() => { sfx('horn'); onPick(sel); }} style={{ flex: 1 }} />
          </View>
        </View>
      )}
    </View>
  );
}

const portrait = (key: string) => {
  if (key.startsWith('hero_') && HEROES[key.slice(5)]) return ART[HEROES[key.slice(5)].art] ?? ART[key];
  if (CARDS[key]) return ART[CARDS[key].art] ?? ART[key];
  return ART[key];
};

export function Dialogue({ lines, bg, title, onDone }: { lines: Line[]; bg: string; title: string; onDone: () => void }) {
  const ins = useSafeAreaInsets();
  const [i, setI] = useState(0);
  const [shown, setShown] = useState(0);
  const line = lines[i];
  const typing = !!line && shown < line.text.length;
  const slide = useRef(new Animated.Value(0)).current;
  useEffect(() => {
    if (!line) return;
    setShown(0);
    slide.setValue(0);
    Animated.timing(slide, { toValue: 1, duration: 320, useNativeDriver: true }).start();
    const iv = setInterval(() => setShown((k) => { if (k + 1 >= line.text.length) clearInterval(iv); return k + 1; }), 28);
    return () => clearInterval(iv);
  }, [i]);
  if (!line) return null;
  const next = () => {
    if (typing) { setShown(line.text.length); return; }
    sfx('page');
    if (i + 1 >= lines.length) onDone(); else setI(i + 1);
  };
  const narr = line.who === '해설';
  const pic = line.portrait && !narr ? portrait(line.portrait) : undefined;
  return (
    <Pressable style={st.fill} onPress={next}>
      <Backdrop source={ART[bg]} blur={1} shade="#0d0906a0" />
      <Text style={[st.dlgTitle, { left: Math.max(ins.left, 18) }]}>{title}</Text>
      {pic !== undefined && (
        <Animated.View key={line.portrait} style={[st.portrait, { left: Math.max(ins.left, 24), opacity: slide, transform: [{ translateX: slide.interpolate({ inputRange: [0, 1], outputRange: [-24, 0] }) }] }]}>
          <Image source={pic} style={st.portraitImg} />
        </Animated.View>
      )}
      <Animated.View style={[st.box, narr && st.boxNarr, { left: Math.max(ins.left, 18) + (pic !== undefined ? 150 : 0), right: Math.max(ins.right, 18), opacity: slide.interpolate({ inputRange: [0, 1], outputRange: [0.6, 1] }) }]}>
        <ImageBackground source={LEATHER} style={[StyleSheet.absoluteFill, { borderRadius: 4, overflow: 'hidden' }]} imageStyle={{ opacity: narr ? 0.55 : 0.8 }}>
          <LinearGradient colors={['#00000055', '#000000cc']} style={StyleSheet.absoluteFill} />
        </ImageBackground>
        <View style={st.boxRim} pointerEvents="none" />
        {!narr && <View style={st.namePlate}><Text style={st.who}>{line.who}</Text></View>}
        <Text style={[st.text, narr && { fontStyle: 'italic', color: '#e8dcc0' }]}>
          {line.text.slice(0, shown)}<Text style={{ color: C.gold2 }}>{typing ? '' : '  ▼'}</Text>
        </Text>
      </Animated.View>
      <Pressable style={[st.skip, { right: Math.max(ins.right, 18) }]} onPress={onDone} hitSlop={10}><Text style={st.skipText}>건너뛰기 »</Text></Pressable>
    </Pressable>
  );
}

const st = StyleSheet.create({
  fill: { flex: 1, backgroundColor: '#0d0906' },
  node: { position: 'absolute', width: 30, alignItems: 'center', overflow: 'visible' },
  seal: { width: 30, height: 30, borderRadius: 15, backgroundColor: '#9a2018', borderWidth: 1.5, borderColor: '#4a0806', alignItems: 'center', justifyContent: 'center',
    boxShadow: '0 3px 5px #000000b0, inset 0 2px 2px #ffffff44, inset 0 -3px 4px #00000066' },
  sealRing: { position: 'absolute', left: 3, top: 3, right: 3, bottom: 3, borderRadius: 12, borderWidth: 1, borderColor: '#ffffff33' },
  sealDone: { backgroundColor: '#5a3a14', borderColor: '#2a1606' },
  sealLocked: { backgroundColor: '#8a7a60', borderColor: '#4a4030', transform: [{ scale: 0.7 }], opacity: 0.75 },
  sealOn: { borderColor: '#f3d98b', transform: [{ scale: 1.15 }] },
  sealText: { fontFamily: F.latin, fontSize: 13, color: '#f6e8c2', fontWeight: '700' },
  labelWrap: { position: 'absolute', top: 31, left: -60, width: 150, alignItems: 'center' },
  nodeLabel: { fontFamily: F.x, fontSize: 10, color: '#2a1606', overflow: 'hidden',
    backgroundColor: '#f3e6c4dd', paddingHorizontal: 5, paddingVertical: 1, borderRadius: 3, borderWidth: 0.5, borderColor: '#6b461288' },
  top: { position: 'absolute', top: 10, flexDirection: 'row', alignItems: 'center', gap: 10 },
  back: { borderWidth: 1, borderColor: '#6b4612', paddingHorizontal: 10, paddingVertical: 5, borderRadius: 3, backgroundColor: '#f3e6c4cc' },
  backText: { fontFamily: F.b, color: '#3b2a12', fontSize: 12 },
  title: { fontFamily: F.x, fontSize: 22, color: '#2a1606', letterSpacing: 4, textShadowColor: '#f3e6c4', textShadowRadius: 6, textShadowOffset: { width: 0, height: 0 } },
  sub: { fontFamily: F.b, fontSize: 11, color: '#3b2a12', backgroundColor: '#f3e6c4aa', paddingHorizontal: 6, borderRadius: 3 },
  panel: { position: 'absolute', top: 12, bottom: 12, width: 250, backgroundColor: '#efe0bd', borderWidth: 2, borderColor: '#2a1606', borderRadius: 5, padding: 14,
    boxShadow: '0 14px 30px #000000e0, 0 2px 4px #00000099' },
  panelRule: { position: 'absolute', left: 5, right: 5, top: 5, bottom: 5, borderRadius: 3, borderWidth: 1, borderColor: '#8a5a1c66' },
  panelArt: { width: '100%', height: 92, borderRadius: 3, backgroundColor: '#0002', borderWidth: 1.5, borderColor: '#6b4612', boxShadow: '0 3px 6px #00000066' },
  book: { fontFamily: F.b, fontSize: 11, color: C.ink2, marginTop: 8 },
  ptitle: { fontFamily: F.x, fontSize: 19, color: C.ink, marginTop: 2 },
  place: { fontFamily: F.r, fontSize: 11, color: C.ink2, marginTop: 2 },
  vs: { flexDirection: 'row', alignItems: 'center', gap: 8, marginTop: 8 },
  vsName: { fontFamily: F.x, fontSize: 12.5, color: C.ink, flexShrink: 1 },
  vsX: { fontFamily: F.latin, fontSize: 11, color: '#8e1b17', fontWeight: '700' },
  goal: { fontFamily: F.r, fontSize: 11.5, lineHeight: 17, color: C.ink, marginTop: 8, padding: 8, backgroundColor: '#0001', borderLeftWidth: 3, borderLeftColor: '#6b4612' },
  btns: { flexDirection: 'row', gap: 8, marginTop: 'auto' },
  dlgTitle: { position: 'absolute', top: 14, fontFamily: F.x, fontSize: 15, color: C.gold, letterSpacing: 3 },
  portrait: { position: 'absolute', bottom: 18, width: 140, height: 176, borderRadius: 5, borderWidth: 3, borderColor: '#d4a94a', overflow: 'hidden', backgroundColor: '#000',
    boxShadow: '0 0 0 2px #2a1606, 0 12px 24px #000000e0' },
  portraitImg: { width: '100%', height: '100%' },
  box: { position: 'absolute', bottom: 18, minHeight: 104, backgroundColor: '#140d07', borderWidth: 1.5, borderColor: '#c9a24acc', borderRadius: 5, paddingHorizontal: 20, paddingVertical: 14,
    boxShadow: '0 0 0 1.5px #000000aa, 0 14px 28px #000000d0' },
  boxNarr: { borderColor: '#c9a24a66' },
  boxRim: { position: 'absolute', left: 4, right: 4, top: 4, bottom: 4, borderRadius: 3, borderWidth: 1, borderColor: '#c9a24a40' },
  namePlate: { position: 'absolute', top: -15, left: 18, paddingHorizontal: 14, paddingVertical: 3, borderRadius: 3, backgroundColor: '#3a1a0c', borderWidth: 1.5, borderColor: '#d4a94a',
    boxShadow: '0 0 0 1px #000000, 0 4px 8px #000000b0' },
  who: { fontFamily: F.x, fontSize: 14, color: C.gold, letterSpacing: 2 },
  text: { fontFamily: F.r, fontSize: 15, lineHeight: 24, color: '#f3ead6', marginTop: 4, textShadowColor: '#000', textShadowOffset: { width: 0, height: 1 }, textShadowRadius: 2 },
  skip: { position: 'absolute', top: 12, paddingHorizontal: 12, paddingVertical: 6, borderWidth: 1, borderColor: '#c9a24a99', borderRadius: 4, backgroundColor: '#1d1206dd',
    boxShadow: '0 3px 8px #000000b0, inset 0 1px 0 #ffffff1a' },
  skipText: { fontFamily: F.b, fontSize: 12, color: '#e6d3a8' },
});
