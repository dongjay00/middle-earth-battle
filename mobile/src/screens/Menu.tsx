// Title screen: every mode, the sound switch and the win/loss record.
import { useEffect, useRef } from 'react';
import { Animated, Pressable, StyleSheet, Text, View } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';
import Constants from 'expo-constants';
import { ART } from '../assets/registry';
import { CARDS, CHAPTERS } from '../game/shared';
import { useData } from '../game/storage';
import { sfx, toggleSound, setMood } from '../game/sound';
import { Backdrop, C, F } from './ui';

export type MenuTarget = 'story' | 'versus' | 'decks' | 'collection' | 'credits';

export function Menu({ go }: { go: (t: MenuTarget) => void }) {
  const ins = useSafeAreaInsets();
  const { progress, sound } = useData();
  const rise = useRef(new Animated.Value(0)).current;
  useEffect(() => {
    setMood('calm');
    Animated.timing(rise, { toValue: 1, duration: 900, useNativeDriver: true }).start();
  }, []);
  const collectible = Object.values(CARDS).filter((c) => !c.token && !c.story).length;
  const items: [MenuTarget, string, string][] = [
    ['story', '스토리', `『호빗』에서 『반지의 제왕』까지 · ${progress.cleared.length}/${CHAPTERS.length}장`],
    ['versus', '1인 대전', '컴퓨터와 겨루기'],
    ['decks', '덱 편집', '나만의 30장 덱 만들기'],
    ['collection', '카드 도감', `${collectible}장의 카드`],
    ['credits', '그림 출처', '퍼블릭 도메인 삽화 목록'],
  ];
  const fadeUp = (d: number) => ({
    opacity: rise,
    transform: [{ translateY: rise.interpolate({ inputRange: [0, 1], outputRange: [16 + d, 0] }) }],
  });
  return (
    <View style={styles.fill}>
      <Backdrop source={ART.bg_menu} shade="#0d0906b0" />
      <View style={styles.center}>
        <Animated.View style={[{ alignItems: 'center' }, fadeUp(0)]}>
          <Text style={styles.pre}>THE WAR OF THE RING</Text>
          <Text style={styles.title}>가운데땅 전투</Text>
          <View style={styles.rule}><View style={styles.ruleLine} /><Text style={styles.ruleStar}>✦</Text><View style={styles.ruleLine} /></View>
          <Text style={styles.sub}>반지 전쟁의 카드 연대기</Text>
        </Animated.View>
        <Animated.View style={[styles.grid, fadeUp(14)]}>
          {items.map(([k, label, sub]) => (
            <Pressable key={k} onPress={() => { sfx('click'); go(k); }} style={({ pressed }) => [styles.btn, k === 'story' && styles.btnWide, pressed && styles.btnPressed]}>
              <Text style={styles.btnLabel}>{label}</Text>
              <Text style={styles.btnSub} numberOfLines={1}>{sub}</Text>
            </Pressable>
          ))}
        </Animated.View>
      </View>
      <Pressable onPress={() => toggleSound() && sfx('click')} style={[styles.snd, { right: Math.max(ins.right, 14) }]} hitSlop={10}>
        <Text style={styles.sndText}>{sound ? '♪ 소리 켜짐' : '♪ 소리 꺼짐'}</Text>
      </Pressable>
      <Text style={styles.foot}>
        비상업 팬 프로젝트 · J.R.R. 톨킨의 작품에 바칩니다 · 전적 {progress.wins}승 {progress.losses}패 · v{Constants.expoConfig?.version}
      </Text>
    </View>
  );
}

const styles = StyleSheet.create({
  fill: { flex: 1, backgroundColor: '#0d0906' },
  shade: { ...StyleSheet.absoluteFill, backgroundColor: '#0d0906b0' },
  center: { flex: 1, alignItems: 'center', justifyContent: 'center', paddingBottom: 10 },
  pre: { fontFamily: F.latin, color: C.gold2, letterSpacing: 7, fontSize: 12 },
  title: { fontFamily: F.x, fontSize: 52, color: C.gold, letterSpacing: 8, marginTop: 12, textShadowColor: '#000', textShadowOffset: { width: 0, height: 3 }, textShadowRadius: 8 },
  rule: { flexDirection: 'row', alignItems: 'center', width: 360, marginVertical: 4 },
  ruleLine: { flex: 1, height: 1, backgroundColor: '#c9a24a88' },
  ruleStar: { color: C.gold2, marginHorizontal: 10, fontSize: 10 },
  sub: { fontFamily: F.b, color: '#e6d3a8', letterSpacing: 6, fontSize: 14 },
  grid: { flexDirection: 'row', flexWrap: 'wrap', justifyContent: 'center', gap: 10, marginTop: 24, width: 640 },
  btn: { width: 200, height: 62, alignItems: 'center', justifyContent: 'center', backgroundColor: '#1d1206ee', borderWidth: 1, borderColor: '#c9a24a88', borderRadius: 4 },
  btnWide: { width: 410 },
  btnPressed: { backgroundColor: '#4a2f10', borderColor: '#fff3c4' },
  btnLabel: { fontFamily: F.x, fontSize: 20, color: C.gold, letterSpacing: 3 },
  btnSub: { fontFamily: F.r, fontSize: 10.5, color: '#c9b48a', marginTop: 3, paddingHorizontal: 8 },
  snd: { position: 'absolute', top: 12, backgroundColor: '#0008', borderWidth: 1, borderColor: '#c9a24a66', paddingHorizontal: 12, paddingVertical: 6, borderRadius: 3 },
  sndText: { fontFamily: F.b, fontSize: 12, color: C.gold },
  foot: { position: 'absolute', bottom: 8, alignSelf: 'center', fontFamily: F.r, fontSize: 10, color: '#a8916a', letterSpacing: 0.5 },
});
