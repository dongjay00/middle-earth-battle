// Title screen and the 1-player setup (faction, hero, difficulty). Plain React Native views over the art.
import { useState } from 'react';
import { ImageBackground, Pressable, ScrollView, StyleSheet, Text, View, Image } from 'react-native';
import { DECKS, hero, artKeyOfHero, FACTION_NAME, type DeckDef, type Difficulty } from '../game/shared';
import Constants from 'expo-constants';
import { ART } from '../assets/registry';

export function Menu({ onVersus }: { onVersus: () => void }) {
  return (
    <ImageBackground source={ART.bg_menu} style={styles.fill} resizeMode="cover">
      <View style={styles.shade} />
      <View style={styles.center}>
        <Text style={styles.pre}>THE WAR OF THE RING</Text>
        <Text style={styles.title}>가운데땅 전투</Text>
        <View style={styles.rule}><View style={styles.ruleLine} /><Text style={styles.ruleStar}>✦</Text><View style={styles.ruleLine} /></View>
        <Text style={styles.sub}>반지 전쟁의 카드 연대기</Text>
        <View style={styles.menuRow}>
          <MenuButton label="1인 대전" sub="컴퓨터와 겨루기" onPress={onVersus} />
          <MenuButton label="스토리" sub="다음 단계에서 열립니다" disabled />
          <MenuButton label="카드 도감" sub="다음 단계에서 열립니다" disabled />
        </View>
      </View>
      <Text style={styles.foot}>비상업 팬 프로젝트 · J.R.R. 톨킨의 작품에 바칩니다 · v{Constants.expoConfig?.version}</Text>
    </ImageBackground>
  );
}

function MenuButton({ label, sub, onPress, disabled }: { label: string; sub: string; onPress?: () => void; disabled?: boolean }) {
  return (
    <Pressable onPress={onPress} disabled={disabled} style={({ pressed }) => [styles.mbtn, disabled && { opacity: 0.45 }, pressed && styles.mbtnPressed]}>
      <Text style={styles.mbLabel}>{label}</Text>
      <Text style={styles.mbSub}>{sub}</Text>
    </Pressable>
  );
}

export interface VersusPick { me: DeckDef; myHero: string; foe: DeckDef; foeHero: string; difficulty: Difficulty }

export function VersusSetup({ onBack, onStart }: { onBack: () => void; onStart: (p: VersusPick) => void }) {
  const [mine, setMine] = useState<DeckDef>(DECKS[0]);
  const [myHero, setMyHero] = useState(DECKS[0].heroes[0]);
  const [diff, setDiff] = useState<Difficulty>('normal');
  const start = () => {
    const others = DECKS.filter((d) => d.id !== mine.id);
    const foe = others[Math.floor(Math.random() * others.length)];
    onStart({ me: mine, myHero, foe, foeHero: foe.heroes[Math.floor(Math.random() * foe.heroes.length)], difficulty: diff });
  };
  return (
    <ImageBackground source={require('../../assets/tex/mat.jpg')} style={styles.fill} resizeMode="cover">
      <View style={styles.header}>
        <Pressable onPress={onBack} style={styles.back}><Text style={styles.backText}>‹ 돌아가기</Text></Pressable>
        <Text style={styles.h1}>1인 대전</Text>
        <Text style={styles.h1sub}>진영과 영웅을 고르세요 · 상대는 무작위</Text>
      </View>
      <ScrollView horizontal contentContainerStyle={styles.banners} showsHorizontalScrollIndicator={false}>
        {DECKS.map((d) => {
          const on = d.id === mine.id;
          const hid = on ? myHero : d.heroes[0];
          return (
            <Pressable key={d.id} onPress={() => { setMine(d); setMyHero(d.heroes[0]); }} style={[styles.banner, { backgroundColor: ENAMEL[d.faction] }, on && styles.bannerOn]}>
              <Image source={ART[artKeyOfHero(hid)] ?? ART.hope_spark} style={styles.bannerArt} />
              <Text style={styles.bannerName}>{d.name}</Text>
              <Text style={styles.bannerFaction}>{FACTION_NAME[d.faction]}</Text>
              <Text style={styles.bannerStyle}>{d.style}</Text>
            </Pressable>
          );
        })}
      </ScrollView>
      <View style={styles.bottom}>
        <View>
          <Text style={styles.label}>영웅</Text>
          <View style={styles.seg}>
            {mine.heroes.map((h) => (
              <Pressable key={h} onPress={() => setMyHero(h)} style={[styles.segBtn, myHero === h && styles.segOn]}>
                <Text style={[styles.segText, myHero === h && styles.segTextOn]}>{hero(h).name}</Text>
              </Pressable>
            ))}
          </View>
          <Text style={styles.power}>{hero(myHero).power.name} ({hero(myHero).power.cost}) · {hero(myHero).power.text}</Text>
        </View>
        <View>
          <Text style={styles.label}>난이도</Text>
          <View style={styles.seg}>
            {(['easy', 'normal', 'hard'] as Difficulty[]).map((d) => (
              <Pressable key={d} onPress={() => setDiff(d)} style={[styles.segBtn, diff === d && styles.segOn]}>
                <Text style={[styles.segText, diff === d && styles.segTextOn]}>{d === 'easy' ? '쉬움' : d === 'normal' ? '보통' : '어려움'}</Text>
              </Pressable>
            ))}
          </View>
        </View>
        <Pressable onPress={start} style={({ pressed }) => [styles.startBtn, pressed && { transform: [{ scale: 0.97 }] }]}>
          <Text style={styles.startText}>전투 시작</Text>
        </Pressable>
      </View>
    </ImageBackground>
  );
}

const ENAMEL: Record<string, string> = {
  gondor: '#1f3550', elves: '#2a4424', mordor: '#4a120c', isengard: '#33363b', dwarves: '#3a2410', shire: '#2f3a1a', neutral: '#4a3216', shadow: '#2a1a38',
};

const gold = '#f3d98b';
const styles = StyleSheet.create({
  fill: { flex: 1, backgroundColor: '#0d0906' },
  shade: { ...StyleSheet.absoluteFill, backgroundColor: '#0d0906a8' },
  center: { flex: 1, alignItems: 'center', justifyContent: 'center' },
  pre: { fontFamily: 'Cinzel', color: '#c9a24a', letterSpacing: 7, fontSize: 13 },
  title: { fontFamily: 'Myeongjo-ExtraBold', fontSize: 58, color: gold, letterSpacing: 8, marginTop: 10, textShadowColor: '#000', textShadowOffset: { width: 0, height: 3 }, textShadowRadius: 8 },
  rule: { flexDirection: 'row', alignItems: 'center', width: 380, marginVertical: 6 },
  ruleLine: { flex: 1, height: 1, backgroundColor: '#c9a24a88' },
  ruleStar: { color: '#c9a24a', marginHorizontal: 10, fontSize: 11 },
  sub: { fontFamily: 'Myeongjo-Bold', color: '#e6d3a8', letterSpacing: 6, fontSize: 15 },
  menuRow: { flexDirection: 'row', gap: 14, marginTop: 34 },
  mbtn: { width: 190, height: 74, alignItems: 'center', justifyContent: 'center', backgroundColor: '#1d1206ee', borderWidth: 1, borderColor: '#c9a24a88', borderRadius: 4 },
  mbtnPressed: { backgroundColor: '#4a2f10', borderColor: '#fff3c4' },
  mbLabel: { fontFamily: 'Myeongjo-ExtraBold', fontSize: 22, color: gold, letterSpacing: 3 },
  mbSub: { fontFamily: 'Myeongjo', fontSize: 11, color: '#c9b48a', marginTop: 4 },
  foot: { position: 'absolute', bottom: 12, alignSelf: 'center', fontFamily: 'Myeongjo', fontSize: 10, color: '#a8916a', letterSpacing: 1 },

  header: { flexDirection: 'row', alignItems: 'baseline', gap: 14, paddingHorizontal: 28, paddingTop: 16 },
  back: { borderWidth: 1, borderColor: '#6b4612', paddingHorizontal: 10, paddingVertical: 4, borderRadius: 3, backgroundColor: '#0001' },
  backText: { fontFamily: 'Myeongjo-Bold', color: '#3b2a12', fontSize: 13 },
  h1: { fontFamily: 'Myeongjo-ExtraBold', fontSize: 26, color: '#2a1c0c', letterSpacing: 4 },
  h1sub: { fontFamily: 'Myeongjo', fontSize: 12, color: '#5b4322' },
  banners: { paddingHorizontal: 24, paddingVertical: 12, gap: 10 },
  banner: { width: 136, height: 178, borderRadius: 4, overflow: 'hidden', borderWidth: 2, borderColor: '#2a1606', alignItems: 'center' },
  bannerOn: { borderColor: '#f3d98b', transform: [{ translateY: -4 }], shadowColor: '#000', shadowOpacity: 0.6, shadowRadius: 8, shadowOffset: { width: 0, height: 6 } },
  bannerArt: { width: '100%', height: 92 },
  bannerName: { fontFamily: 'Myeongjo-ExtraBold', fontSize: 15, color: gold, marginTop: 8, letterSpacing: 1 },
  bannerFaction: { fontFamily: 'Myeongjo', fontSize: 11, color: '#e6d3a8', marginTop: 2 },
  bannerStyle: { fontFamily: 'Myeongjo', fontSize: 10, color: '#c9b48a', marginTop: 6, paddingHorizontal: 6, textAlign: 'center' },
  bottom: { flexDirection: 'row', alignItems: 'flex-end', gap: 26, paddingHorizontal: 28, paddingBottom: 16, marginTop: 'auto' },
  label: { fontFamily: 'Myeongjo-ExtraBold', fontSize: 14, color: '#5b4322', letterSpacing: 2, marginBottom: 6 },
  seg: { flexDirection: 'row', borderWidth: 1, borderColor: '#6b4612', borderRadius: 4, overflow: 'hidden' },
  segBtn: { paddingHorizontal: 14, paddingVertical: 8, backgroundColor: '#0001' },
  segOn: { backgroundColor: '#3a2410' },
  segText: { fontFamily: 'Myeongjo-Bold', fontSize: 13, color: '#2a1c0c' },
  segTextOn: { color: gold },
  power: { fontFamily: 'Myeongjo', fontSize: 11, color: '#5b4322', marginTop: 6, maxWidth: 300 },
  startBtn: { marginLeft: 'auto', paddingHorizontal: 38, paddingVertical: 14, borderRadius: 4, backgroundColor: '#d9ad4a', borderWidth: 2, borderColor: '#2a1606' },
  startText: { fontFamily: 'Myeongjo-ExtraBold', fontSize: 20, color: '#2a1606', letterSpacing: 6 },
});
