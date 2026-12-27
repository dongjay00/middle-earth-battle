// Title screen: every mode, the sound switch and the win/loss record.
import { useEffect, useRef } from 'react';
import { Animated, ImageBackground, Pressable, StyleSheet, Text, View } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';
import Constants from 'expo-constants';
import { ART } from '../assets/registry';
import { CARDS, CHAPTERS } from '../game/shared';
import { TUTORIAL_ID } from '@meb/core/tutorial/tutorial';
import { useData } from '../game/storage';
import { sfx, toggleSound, setMood } from '../game/sound';
import { LinearGradient } from 'expo-linear-gradient';
import { Backdrop, C, F, GoldTitle } from './ui';

const LEATHER = require('../../assets/tex/leather.jpg');

export type MenuTarget = 'tutorial' | 'story' | 'versus' | 'decks' | 'collection' | 'credits';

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
    ['tutorial', '튜토리얼', progress.cleared.includes(TUTORIAL_ID) ? '규칙 다시 익히기 · 완료' : '처음이라면 여기부터'],
    ['story', '스토리', `『호빗』·『반지의 제왕』 · ${CHAPTERS.filter((c) => progress.cleared.includes(c.id)).length}/${CHAPTERS.length}장`],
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
          <GoldTitle text="가운데땅 전투" size={52} width={520} height={76} letterSpacing={8} />
          <View style={styles.rule}><View style={styles.ruleLine} /><Text style={styles.ruleStar}>✦</Text><View style={styles.ruleLine} /></View>
          <Text style={styles.sub}>반지 전쟁의 카드 연대기</Text>
        </Animated.View>
        <Animated.View style={[styles.grid, fadeUp(14)]}>
          {items.map(([k, label, sub]) => (
            <Pressable key={k} onPress={() => { sfx('click'); go(k); }} style={({ pressed }) => [styles.btn, pressed && styles.btnPressed]}>
              {({ pressed }) => (
                <>
                  <ImageBackground source={LEATHER} style={[StyleSheet.absoluteFill, styles.btnFace]} imageStyle={{ opacity: 0.85 }}>
                    <LinearGradient colors={pressed ? ['#5a3a1888', '#2a160888'] : ['#ffffff12', '#00000000', '#000000aa']} style={StyleSheet.absoluteFill} />
                  </ImageBackground>
                  <View style={styles.btnRim} pointerEvents="none" />
                  <Text style={styles.btnStar} pointerEvents="none">✦</Text>
                  <Text style={[styles.btnStar, { left: undefined, right: 12 }]} pointerEvents="none">✦</Text>
                  <Text style={styles.btnLabel}>{label}</Text>
                  <Text style={styles.btnSub} numberOfLines={1}>{sub}</Text>
                </>
              )}
            </Pressable>
          ))}
        </Animated.View>
      </View>
      <LinearGradient colors={['#000000cc', '#00000000']} style={styles.topShade} pointerEvents="none" />
      <LinearGradient colors={['#00000000', '#000000cc']} style={styles.bottomShade} pointerEvents="none" />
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

  rule: { flexDirection: 'row', alignItems: 'center', width: 360, marginVertical: 4 },
  ruleLine: { flex: 1, height: 1, backgroundColor: '#c9a24a88' },
  ruleStar: { color: C.gold2, marginHorizontal: 10, fontSize: 10 },
  sub: { fontFamily: F.b, color: '#e6d3a8', letterSpacing: 6, fontSize: 14 },
  grid: { flexDirection: 'row', flexWrap: 'wrap', justifyContent: 'center', gap: 10, marginTop: 24, width: 640 },
  btn: { width: 200, height: 64, alignItems: 'center', justifyContent: 'center', backgroundColor: '#1d1206', borderWidth: 1, borderColor: '#c9a24acc', borderRadius: 5,
    boxShadow: '0 8px 18px #000000d0, 0 0 0 1px #000000aa, inset 0 1px 0 #ffffff26' },
  btnPressed: { borderColor: '#fff3c4', transform: [{ translateY: 2 }], boxShadow: '0 3px 8px #000000d0, 0 0 16px #e2b45355, inset 0 2px 6px #000000aa' },
  btnFace: { borderRadius: 4, overflow: 'hidden' },
  btnRim: { position: 'absolute', left: 3, right: 3, top: 3, bottom: 3, borderRadius: 3, borderWidth: 1, borderColor: '#c9a24a44' },
  btnStar: { position: 'absolute', left: 12, top: '42%', fontSize: 9, color: '#c9a24a99' },
  btnLabel: { fontFamily: F.x, fontSize: 20, color: C.gold, letterSpacing: 3, textShadowColor: '#000', textShadowOffset: { width: 0, height: 2 }, textShadowRadius: 3 },
  btnSub: { fontFamily: F.r, fontSize: 10.5, color: '#c9b48a', marginTop: 3, paddingHorizontal: 8 },
  snd: { position: 'absolute', top: 12, backgroundColor: '#1d1206dd', borderWidth: 1, borderColor: '#c9a24a99', paddingHorizontal: 12, paddingVertical: 6, borderRadius: 4,
    boxShadow: '0 3px 8px #000000b0, inset 0 1px 0 #ffffff1a' },
  topShade: { position: 'absolute', left: 0, right: 0, top: 0, height: 90 },
  bottomShade: { position: 'absolute', left: 0, right: 0, bottom: 0, height: 70 },
  sndText: { fontFamily: F.b, fontSize: 12, color: C.gold },
  foot: { position: 'absolute', bottom: 8, alignSelf: 'center', fontFamily: F.r, fontSize: 10, color: '#a8916a', letterSpacing: 0.5 },
});
