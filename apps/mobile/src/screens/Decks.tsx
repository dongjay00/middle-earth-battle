// 1인 대전 설정 (every web option) and the 30-card deck builder, laid out for a landscape phone:
// big touch targets, one scrolling column of choices, a sticky start button.
import { useMemo, useState } from 'react';
import { FlatList, Image, Modal, Pressable, ScrollView, StyleSheet, Text, TextInput, View, useWindowDimensions } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';
import { LinearGradient } from 'expo-linear-gradient';
import { Canvas, Path, Skia } from '@shopify/react-native-skia';
import {
  CARDS, DECKS, DECK_SIZE, FACTION_NAME, artKeyOfHero, card, deckProblems, hero, maxCopies, poolFor,
  type CardDef, type DeckDef, type Difficulty, type PlayerId,
} from '../game/shared';
import { ART } from '../assets/registry';
import { deleteDeck, saveDeck, useData, type CustomDeck } from '../game/storage';
import { sfx } from '../game/sound';
import { Btn, CardModal, CardThumb, C, F, Header, Label, Page, Seg } from './ui';

export interface VersusChoice {
  me: { hero: string; cards: string[] };
  foe: { hero: string; cards: string[] };
  difficulty: Difficulty;
  first: PlayerId | 'random';
  hp: number;
}
const ENAMEL: Record<string, [string, string]> = {
  gondor: ['#2f4a6a', '#14202f'], elves: ['#3f6434', '#182a14'], mordor: ['#7a1d14', '#2a0705'], isengard: ['#4a4d53', '#1a1b1e'],
  dwarves: ['#6a4418', '#2a1806'], shire: ['#55652a', '#222a10'], neutral: ['#6e4a22', '#2c1a08'],
};

/** Banner width: wide enough that every faction blurb (up to ~45 characters) fits in 4–5 lines. */
const BANNER_W = 138;

const UI_EMBLEM: Record<string, number> = {
  gondor: require('../../assets/ui/emblem_gondor.webp'), elves: require('../../assets/ui/emblem_elves.webp'),
  mordor: require('../../assets/ui/emblem_mordor.webp'), isengard: require('../../assets/ui/emblem_isengard.webp'),
  dwarves: require('../../assets/ui/emblem_dwarves.webp'), shire: require('../../assets/ui/emblem_shire.webp'),
  neutral: require('../../assets/ui/emblem_neutral.webp'),
};
/** Swallow-tailed end of a faction banner, with a gold edge. */
function BannerTail({ color, on }: { color: string; on: boolean }) {
  const w = BANNER_W, h = 16;
  const p = Skia.Path.MakeFromSVGString(`M0 0H${w}V${h}L${w / 2} 3L0 ${h}Z`)!;
  const edge = Skia.Path.MakeFromSVGString(`M0.7 0V${h - 0.7}L${w / 2} 3.5L${w - 0.7} ${h - 0.7}V0`)!;
  return (
    <Canvas style={{ width: w, height: h, marginTop: -1.5 }} pointerEvents="none">
      <Path path={p} color={color} />
      <Path path={edge} color={on ? '#f3d98b' : '#b8862e'} style="stroke" strokeWidth={1.5} />
    </Canvas>
  );
}

export function VersusSetup({ onBack, onStart, onDecks }: { onBack: () => void; onStart: (c: VersusChoice) => void; onDecks: () => void }) {
  const { decks } = useData();
  const { height: winH } = useWindowDimensions();
  // the text block needs ~142pt; the picture takes what is left, so banner (with its tail) and the start row
  // always fit one above the other, from a 375pt-tall phone up
  const bannerH = Math.min(236, Math.max(200, winH - 178));
  const artH = bannerH - 142;
  const ready = decks.filter((d) => deckProblems(d).length === 0);
  const [mine, setMine] = useState<DeckDef>(DECKS[0]);
  const [myHero, setMyHero] = useState(DECKS[0].heroes[0]);
  const [list, setList] = useState('default');
  const [foe, setFoe] = useState<string>('random');
  const [foeHero, setFoeHero] = useState<string>('random');
  const [diff, setDiff] = useState<Difficulty>('normal');
  const [first, setFirst] = useState<'random' | 0 | 1>('random');
  const [hp, setHp] = useState(30);
  const [peek, setPeek] = useState(false);
  const mineCustom = ready.filter((d) => d.faction === mine.faction);
  const cards = list === 'default' ? mine.cards : ready.find((d) => d.id === list)?.cards ?? mine.cards;
  const foeDeck = DECKS.find((d) => d.id === foe);

  const start = () => {
    sfx('horn');
    const fd = foeDeck ?? DECKS[Math.floor(Math.random() * DECKS.length)];
    const fh = foeHero === 'random' || !foeDeck ? fd.heroes[Math.floor(Math.random() * fd.heroes.length)] : foeHero;
    onStart({ me: { hero: myHero, cards }, foe: { hero: fh, cards: fd.cards }, difficulty: diff, first, hp });
  };

  return (
    <Page>
      <Header title="1인 대전" sub="진영과 영웅을 고르고 컴퓨터와 겨루세요" onBack={onBack} />
      <View style={{ flex: 1, flexDirection: 'row' }}>
        {/* faction banners, with the summary and the start button underneath */}
        <View style={{ flexBasis: '58%' }}>
        <ScrollView horizontal showsHorizontalScrollIndicator={false} style={{ flexGrow: 0 }} contentContainerStyle={vs.banners}>
          {DECKS.map((d) => {
            const on = d.id === mine.id;
            const hid = on ? myHero : d.heroes[0];
            return (
              <Pressable key={d.id} onPress={() => { sfx('click'); setMine(d); setMyHero(d.heroes[0]); setList('default'); }}
                style={[vs.bannerWrap, on && vs.bannerWrapOn]}>
                <View style={[vs.banner, { height: bannerH }, on && vs.bannerOn]}>
                  <LinearGradient colors={[ENAMEL[d.faction][0], ENAMEL[d.faction][1]]} style={StyleSheet.absoluteFill} />
                  <View>
                    <Image source={ART[artKeyOfHero(hid)] ?? ART.hope_spark} style={[vs.bannerArt, { height: artH }]} />
                    <LinearGradient colors={['#00000000', '#00000000', ENAMEL[d.faction][0]]} locations={[0, 0.55, 1]} style={StyleSheet.absoluteFill} />
                  </View>
                  <View style={vs.medal}>
                    <LinearGradient colors={[ENAMEL[d.faction][0], ENAMEL[d.faction][1]]} style={[StyleSheet.absoluteFill, { borderRadius: 18 }]} />
                    <Image source={UI_EMBLEM[d.faction]} style={vs.medalImg} tintColor="#f3d98b" />
                  </View>
                  <Text style={vs.bannerName} numberOfLines={1}>{d.name}</Text>
                  <Text style={vs.bannerFaction}>{FACTION_NAME[d.faction]}</Text>
                  <View style={vs.goldLine} />
                  <View style={vs.stylePill}><Text style={vs.bannerStyle}>{d.style}</Text></View>
                  <Text style={vs.bannerBlurb}>{d.blurb}</Text>
                </View>
                <BannerTail color={ENAMEL[d.faction][1]} on={on} />
              </Pressable>
            );
          })}
        </ScrollView>
          <View style={vs.startRow}>
            <View style={{ flex: 1 }}>
              <Text style={vs.summary} numberOfLines={1}>{mine.name} · {hero(myHero).name}</Text>
              <Text style={vs.summarySub} numberOfLines={1}>
                상대 {foeDeck ? `${FACTION_NAME[foeDeck.faction]}${foeHero !== 'random' ? ` · ${hero(foeHero).name}` : ''}` : '무작위'} · {diff === 'easy' ? '쉬움' : diff === 'normal' ? '보통' : '어려움'} · 체력 {hp}
              </Text>
            </View>
            <Btn label="전투 시작" primary onPress={start} style={{ paddingHorizontal: 30, paddingVertical: 9 }} />
          </View>
        </View>
        {/* options */}
        <ScrollView style={{ flex: 1 }} contentContainerStyle={{ paddingRight: 16, paddingLeft: 8, paddingBottom: 16 }}>
          <Label>영웅</Label>
          <View style={{ gap: 6 }}>
            {mine.heroes.map((h) => {
              const H = hero(h); const on = myHero === h;
              return (
                <Pressable key={h} onPress={() => { sfx('click'); setMyHero(h); }} style={({ pressed }) => [vs.heroCard, on && vs.heroOn, pressed && { transform: [{ translateY: 1 }] }]}>
                  {on && <LinearGradient colors={['#5a3a18', '#2a1a08']} style={[StyleSheet.absoluteFill, { borderRadius: 5 }]} />}
                  {!on && <LinearGradient colors={['#fbf1d8', '#e3cd9a']} style={[StyleSheet.absoluteFill, { borderRadius: 5 }]} />}
                  <Image source={ART[H.art] ?? ART[artKeyOfHero(h)]} style={vs.heroImg} />
                  <View style={{ flex: 1 }}>
                    <Text style={[vs.heroName, on && { color: C.gold }]}>{H.name}</Text>
                    <Text style={[vs.heroPower, on && { color: '#e6d3a8' }]} numberOfLines={2}>{H.power.name} ({H.power.cost}) · {H.power.text}</Text>
                  </View>
                </Pressable>
              );
            })}
          </View>
          <Label>덱</Label>
          <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 6, alignItems: 'center' }}>
            <Seg wrap small items={[{ v: 'default', label: '기본 덱' }, ...mineCustom.map((d) => ({ v: d.id, label: d.name }))]} value={list} onChange={setList} />
            <Btn label="덱 보기" onPress={() => setPeek(true)} />
            <Btn label="＋ 덱 편집기" onPress={onDecks} />
          </View>
          <Label>상대</Label>
          <FoeGrid value={foe} onChange={(v) => { setFoe(v); setFoeHero('random'); }} />
          {foeDeck && (
            <View style={{ marginTop: 6 }}>
              <Seg small items={[{ v: 'random', label: '영웅 무작위' }, ...foeDeck.heroes.map((h) => ({ v: h, label: hero(h).name }))]} value={foeHero} onChange={setFoeHero} />
            </View>
          )}
          <View style={{ flexDirection: 'row', gap: 18, flexWrap: 'wrap' }}>
            <View>
              <Label>난이도</Label>
              <Seg items={[{ v: 'easy', label: '쉬움' }, { v: 'normal', label: '보통' }, { v: 'hard', label: '어려움' }] as { v: Difficulty; label: string }[]} value={diff} onChange={setDiff} />
            </View>
            <View>
              <Label>선공</Label>
              <Seg items={[{ v: 'random', label: '무작위' }, { v: 0, label: '내가 먼저' }, { v: 1, label: '상대가 먼저' }] as { v: 'random' | 0 | 1; label: string }[]} value={first} onChange={setFirst} />
            </View>
            <View>
              <Label>시작 체력</Label>
              <Seg items={[20, 30, 40].map((v) => ({ v, label: String(v) }))} value={hp} onChange={setHp} />
            </View>
          </View>
        </ScrollView>
      </View>
      <DeckPeek visible={peek} title={list === 'default' ? mine.name : ready.find((d) => d.id === list)?.name ?? ''} cards={cards} onClose={() => setPeek(false)} />
    </Page>
  );
}

/** Opponent faction: 「무작위」 standing two rows tall on the left, the six factions in an even 3×2 grid
 *  (same design as the web), so no row is left ragged. */
function FoeGrid({ value, onChange }: { value: string; onChange: (v: string) => void }) {
  const pick = (v: string) => { sfx('click', 0.7); onChange(v); };
  return (
    <View style={fg.box}>
      <Pressable onPress={() => pick('random')} style={[fg.cell, fg.random, value === 'random' && fg.on]}>
        <Text style={[fg.text, value === 'random' && fg.textOn]}>무작위</Text>
      </Pressable>
      <View style={fg.grid}>
        {[0, 1].map((row) => (
          <View key={row} style={fg.row}>
            {DECKS.slice(row * 3, row * 3 + 3).map((d) => (
              <Pressable key={d.id} onPress={() => pick(d.id)} style={[fg.cell, fg.flex, value === d.id && fg.on]}>
                <Text style={[fg.text, value === d.id && fg.textOn]} numberOfLines={1} adjustsFontSizeToFit minimumFontScale={0.75}>{FACTION_NAME[d.faction]}</Text>
              </Pressable>
            ))}
          </View>
        ))}
      </View>
    </View>
  );
}

function DeckPeek({ visible, title, cards, onClose }: { visible: boolean; title: string; cards: string[]; onClose: () => void }) {
  const counts = useMemo(() => {
    const m = new Map<string, number>();
    cards.forEach((c) => m.set(c, (m.get(c) ?? 0) + 1));
    return [...m.entries()].sort((a, b) => card(a[0]).cost - card(b[0]).cost);
  }, [cards]);
  return (
    <Modal visible={visible} transparent animationType="fade" supportedOrientations={['landscape']} onRequestClose={onClose}>
      <Pressable style={vs.peekBg} onPress={onClose}>
        <Text style={vs.peekTitle}>{title} · {cards.length}장</Text>
        <ScrollView horizontal contentContainerStyle={{ gap: 6, paddingHorizontal: 20, alignItems: 'center' }}>
          {counts.map(([id, n]) => (
            <View key={id}>
              <CardThumb cardId={id} width={104} />
              {n > 1 && <Text style={vs.peekN}>×{n}</Text>}
            </View>
          ))}
        </ScrollView>
        <Text style={vs.peekHint}>밀어서 넘겨 보기 · 아무 곳이나 누르면 닫힙니다</Text>
      </Pressable>
    </Modal>
  );
}

/** Six faction plaques in a 3×2 grid, each with its emblem. Changing faction keeps only the neutral cards. */
function FactionPicker({ visible, value, onPick, onClose }: { visible: boolean; value: string; onPick: (f: DeckDef['faction']) => void; onClose: () => void }) {
  return (
    <Modal visible={visible} transparent animationType="fade" supportedOrientations={['landscape']} onRequestClose={onClose}>
      <Pressable style={db.pickBg} onPress={onClose}>
        <Text style={db.pickTitle}>진영 선택</Text>
        <Text style={db.pickSub}>진영을 바꾸면 중립 카드만 덱에 남습니다</Text>
        <View style={db.pickGrid}>
          {DECKS.map((d) => {
            const on = d.faction === value;
            return (
              <Pressable key={d.id} onPress={() => { sfx('click'); onPick(d.faction); }} style={({ pressed }) => [db.pickCell, on && db.pickOn, pressed && { transform: [{ translateY: 1 }] }]}>
                <LinearGradient colors={[ENAMEL[d.faction][0], ENAMEL[d.faction][1]]} style={[StyleSheet.absoluteFill, { borderRadius: 4 }]} />
                <Image source={UI_EMBLEM[d.faction]} style={db.pickEmblem} tintColor="#f3d98b" />
                <Text style={db.pickName}>{FACTION_NAME[d.faction]}</Text>
                <Text style={db.pickDeck}>{d.name}</Text>
              </Pressable>
            );
          })}
        </View>
      </Pressable>
    </Modal>
  );
}

// ═══════════════════════════════════════════════════════════
//  DECK BUILDER
// ═══════════════════════════════════════════════════════════
export function DeckBuilder({ onBack }: { onBack: () => void }) {
  const { decks } = useData();
  const { width } = useWindowDimensions();
  const ins = useSafeAreaInsets();
  const blank = (f: DeckDef = DECKS[0]): CustomDeck => ({ id: 'd' + Date.now(), name: `나의 ${FACTION_NAME[f.faction]} 덱`, faction: f.faction, hero: f.heroes[0], cards: [] });
  const [cur, setCur] = useState<CustomDeck>(decks[0] ?? blank());
  const [cost, setCost] = useState<number | 'all'>('all');
  const [own, setOwn] = useState<'all' | 'faction' | 'neutral'>('all');
  const [big, setBig] = useState<string | null>(null);
  const [msg, setMsg] = useState<string | null>(null);
  const [pickFaction, setPickFaction] = useState(false);
  const fdeck = DECKS.find((d) => d.faction === cur.faction)!;
  const pool = poolFor(cur.faction).filter((c) =>
    (cost === 'all' || (cost === 7 ? c.cost >= 7 : c.cost === cost)) &&
    (own === 'all' || (own === 'neutral' ? c.faction === 'neutral' : c.faction !== 'neutral')));
  const count = (id: string) => cur.cards.filter((c) => c === id).length;
  const flash = (t: string) => { setMsg(t); setTimeout(() => setMsg(null), 1600); };
  const add = (c: CardDef) => {
    if (cur.cards.length >= DECK_SIZE) { flash('덱이 가득 찼습니다'); return; }
    if (count(c.id) >= maxCopies(c)) { flash(c.rarity === 'legendary' ? '전설 카드는 1장까지' : '같은 카드는 2장까지'); return; }
    sfx('draw');
    setCur({ ...cur, cards: [...cur.cards, c.id] });
  };
  const remove = (id: string) => {
    const i = cur.cards.lastIndexOf(id);
    if (i < 0) return;
    sfx('page');
    setCur({ ...cur, cards: cur.cards.filter((_, k) => k !== i) });
  };
  const setFaction = (f: DeckDef['faction']) => {
    const d = DECKS.find((x) => x.faction === f)!;
    setCur({ ...cur, faction: f, hero: d.heroes[0], cards: cur.cards.filter((c) => CARDS[c].faction === 'neutral') });
  };
  const listed = useMemo(() => {
    const m = new Map<string, number>();
    cur.cards.forEach((c) => m.set(c, (m.get(c) ?? 0) + 1));
    return [...m.entries()].sort((a, b) => card(a[0]).cost - card(b[0]).cost || card(a[0]).name.localeCompare(card(b[0]).name));
  }, [cur.cards]);
  const curve = Array.from({ length: 8 }, (_, i) => cur.cards.filter((c) => (i === 7 ? card(c).cost >= 7 : card(c).cost === i)).length);
  const problems = deckProblems(cur);
  const sideW = 250;
  const gridW = width - Math.max(ins.left, 10) - Math.max(ins.right, 10) - sideW - 30;
  const cols = Math.max(3, Math.floor(gridW / 96));
  const cw = Math.floor(gridW / cols) - 6;

  return (
    <Page>
      <Header title="덱 편집기" sub="누르면 추가 · 길게 누르면 크게 보기" onBack={onBack} />
      <View style={{ flex: 1, flexDirection: 'row' }}>
        <View style={{ flex: 1, paddingLeft: 12 }}>
          <View style={{ flexDirection: 'row', gap: 8, marginBottom: 6, flexWrap: 'wrap' }}>
            <Seg small items={[{ v: 'all', label: '전체' }, { v: 'faction', label: FACTION_NAME[cur.faction] }, { v: 'neutral', label: '중립' }] as { v: 'all' | 'faction' | 'neutral'; label: string }[]} value={own} onChange={setOwn} />
            <Seg small items={[{ v: 'all' as const, label: '비용' }, ...[0, 1, 2, 3, 4, 5, 6, 7].map((c) => ({ v: c, label: c === 7 ? '7+' : String(c) }))] as { v: number | 'all'; label: string }[]} value={cost} onChange={setCost} />
          </View>
          <FlatList
            key={cols}
            data={pool}
            numColumns={cols}
            keyExtractor={(c) => c.id}
            initialNumToRender={cols * 2}
            windowSize={5}
            contentContainerStyle={{ paddingBottom: 16 }}
            renderItem={({ item }) => {
              const n = count(item.id); const full = n >= maxCopies(item);
              return (
                <Pressable onPress={() => add(item)} onLongPress={() => { sfx('page'); setBig(item.id); }} style={{ margin: 3 }}>
                  <CardThumb cardId={item.id} width={cw} dim={full} />
                  {n > 0 && <Text style={db.n}>{n}/{maxCopies(item)}</Text>}
                </Pressable>
              );
            }}
          />
        </View>
        <View style={[db.side, { width: sideW, marginRight: 10 }]}>
          <ScrollView horizontal showsHorizontalScrollIndicator={false} style={{ flexGrow: 0 }} contentContainerStyle={{ gap: 4 }}>
            {decks.map((d) => (
              <Pressable key={d.id} onPress={() => setCur(d)} style={[db.chip, cur.id === d.id && db.chipOn]}>
                <Text style={[db.chipText, cur.id === d.id && { color: C.gold }]} numberOfLines={1}>{d.name}</Text>
              </Pressable>
            ))}
            <Pressable onPress={() => setCur(blank(fdeck))} style={db.chip}><Text style={db.chipText}>＋ 새 덱</Text></Pressable>
          </ScrollView>
          <TextInput value={cur.name} maxLength={16} onChangeText={(t) => setCur({ ...cur, name: t })} style={db.name} />
          {/* faction (opens a picker), then the hero: compact, so the card list below gets the room */}
          <View style={db.idRow}>
            <Pressable onPress={() => { sfx('click'); setPickFaction(true); }} style={({ pressed }) => [db.factionBtn, pressed && { transform: [{ translateY: 1 }] }]}>
              <LinearGradient colors={[ENAMEL[cur.faction][0], ENAMEL[cur.faction][1]]} style={[StyleSheet.absoluteFill, { borderRadius: 4 }]} />
              <Image source={UI_EMBLEM[cur.faction]} style={db.factionEmblem} tintColor="#f3d98b" />
              <Text style={db.factionText} numberOfLines={1} adjustsFontSizeToFit minimumFontScale={0.8}>{FACTION_NAME[cur.faction]}</Text>
              <Text style={db.factionCaret}>진영 바꾸기 ▾</Text>
            </Pressable>
          </View>
          <View style={{ marginTop: 5 }}>
            <Seg small items={fdeck.heroes.map((h) => ({ v: h, label: hero(h).name }))} value={cur.hero} onChange={(h) => setCur({ ...cur, hero: h })} />
          </View>
          <View style={db.curve}>
            {curve.map((n, i) => (
              <View key={i} style={db.bar}>
                <View style={[db.barFill, { height: `${Math.min(100, n * 12)}%` }]} />
                <Text style={db.barLabel}>{i === 7 ? '7+' : i}</Text>
              </View>
            ))}
            <Text style={[db.count, cur.cards.length === DECK_SIZE && { color: '#2f6a2c' }]}>{cur.cards.length}<Text style={{ fontSize: 11 }}>/{DECK_SIZE}</Text></Text>
          </View>
          <ScrollView style={db.list}>
            {listed.map(([id, n]) => {
              const c = card(id);
              return (
                <Pressable key={id} onPress={() => remove(id)} style={db.row}>
                  <Text style={db.rowCost}>{c.cost}</Text>
                  <Text style={[db.rowName, c.rarity === 'legendary' && { color: '#ffd27a' }]} numberOfLines={1}>{c.name}</Text>
                  <Text style={db.rowN}>{n > 1 ? `×${n}` : ''}</Text>
                </Pressable>
              );
            })}
            {!listed.length && <Text style={db.empty}>왼쪽에서 카드를 눌러 덱을 채우세요. 여기서 누르면 뺍니다.</Text>}
          </ScrollView>
          {problems.length > 0 && cur.cards.length > 0 && <Text style={db.problem} numberOfLines={1}>{problems[0]}</Text>}
          <View style={{ flexDirection: 'row', gap: 5, marginTop: 6 }}>
            <Btn label="기본 덱" onPress={() => setCur({ ...cur, cards: [...fdeck.cards] })} />
            <Btn label="삭제" onPress={() => { deleteDeck(cur.id); setCur(decks.find((d) => d.id !== cur.id) ?? blank()); flash('삭제했습니다'); }} />
            <Btn label="저장" primary style={{ flex: 1, paddingHorizontal: 8, paddingVertical: 8 }}
              onPress={() => { saveDeck(cur); sfx('horn'); flash(problems.length ? '저장했습니다 (완성되지 않은 덱은 대전에 쓸 수 없습니다)' : '저장했습니다'); }} />
          </View>
        </View>
      </View>
      {msg && <View style={db.toast} pointerEvents="none"><Text style={db.toastText}>{msg}</Text></View>}
      <FactionPicker visible={pickFaction} value={cur.faction} onClose={() => setPickFaction(false)}
        onPick={(f) => { setPickFaction(false); if (f !== cur.faction) setFaction(f); }} />
      <CardModal cardId={big} onClose={() => setBig(null)}>
        {big && <Btn label={`덱에 넣기 (${count(big)}/${maxCopies(card(big))})`} primary onPress={() => add(card(big))} />}
      </CardModal>
    </Page>
  );
}

const vs = StyleSheet.create({
  banners: { paddingHorizontal: 12, paddingVertical: 6, gap: 8, alignItems: 'flex-start' },
  bannerWrap: { width: BANNER_W, alignItems: 'center', marginTop: 6, boxShadow: '0 10px 16px #00000080' },
  bannerWrapOn: { transform: [{ translateY: -6 }], boxShadow: '0 16px 22px #000000b0' },
  banner: { width: BANNER_W, borderRadius: 3, overflow: 'hidden', borderWidth: 1.5, borderColor: '#b8862e',
    boxShadow: 'inset 0 0 0 1.5px #2a1606, inset 0 1px 0 #ffffff33' },
  bannerOn: { borderColor: '#f3d98b', boxShadow: 'inset 0 0 0 1.5px #2a1606, inset 0 0 14px #f3d98b55' },
  bannerArt: { width: '100%' },
  medal: { alignSelf: 'center', marginTop: -20, width: 36, height: 36, borderRadius: 18, borderWidth: 2, borderColor: '#d4a94a', alignItems: 'center', justifyContent: 'center',
    boxShadow: '0 0 0 1.5px #2a1606, 0 3px 6px #000000c0' },
  medalImg: { width: 22, height: 22 },
  bannerName: { fontFamily: F.x, fontSize: 14, color: C.gold, letterSpacing: 1, textAlign: 'center', marginTop: 4,
    textShadowColor: '#000', textShadowOffset: { width: 0, height: 1 }, textShadowRadius: 2 },
  bannerFaction: { fontFamily: F.r, fontSize: 10.5, color: '#e6d3a8', marginTop: 1, textAlign: 'center' },
  goldLine: { height: 1, marginHorizontal: 18, marginTop: 5, backgroundColor: '#c9a24a77' },
  stylePill: { alignSelf: 'center', marginTop: 5, paddingHorizontal: 7, paddingVertical: 2, borderRadius: 9, borderWidth: 1, borderColor: '#c9a24a77', backgroundColor: '#00000044' },
  bannerStyle: { fontFamily: F.b, fontSize: 9, color: '#f3d98bdd', textAlign: 'center' },
  bannerBlurb: { fontFamily: F.r, fontSize: 9.6, lineHeight: 13.2, color: '#e6d3a8', textAlign: 'center', paddingHorizontal: 6, marginTop: 5 },
  heroCard: { flexDirection: 'row', gap: 9, alignItems: 'center', padding: 7, borderRadius: 5, borderWidth: 1, borderColor: '#6b4612',
    boxShadow: '0 2px 0 #6b461266, 0 3px 6px #00000033, inset 0 1px 0 #ffffffaa' },
  heroOn: { borderColor: '#d4a94a', boxShadow: '0 0 0 1px #2a1606, 0 4px 10px #00000080, inset 0 1px 0 #ffffff26' },
  heroImg: { width: 46, height: 46, borderRadius: 23, borderWidth: 2, borderColor: '#d4a94a', boxShadow: '0 0 0 1.5px #2a1606, 0 2px 5px #000000a0' },
  heroName: { fontFamily: F.x, fontSize: 14, color: C.ink },
  heroPower: { fontFamily: F.r, fontSize: 10.5, lineHeight: 14, color: C.ink2 },
  startRow: { flexDirection: 'row', alignItems: 'center', gap: 10, marginTop: 'auto', marginBottom: 10, marginLeft: 14, marginRight: 6,
    paddingVertical: 6, paddingHorizontal: 9, backgroundColor: '#5a3a1414', borderRadius: 6, borderWidth: 1, borderColor: '#6b461255', boxShadow: 'inset 0 2px 6px #00000033, 0 1px 0 #fff8e6aa' },
  summary: { fontFamily: F.x, fontSize: 14, color: C.ink },
  summarySub: { fontFamily: F.r, fontSize: 11, color: C.ink2, marginTop: 2 },
  peekBg: { flex: 1, backgroundColor: '#000d', justifyContent: 'center', gap: 12 },
  peekTitle: { fontFamily: F.x, fontSize: 17, color: C.gold, textAlign: 'center', letterSpacing: 2 },
  peekN: { position: 'absolute', right: 2, top: '45%', fontFamily: F.latin, fontWeight: '700', fontSize: 13, color: C.gold, backgroundColor: '#2a1606', paddingHorizontal: 6, borderRadius: 8, overflow: 'hidden' },
  peekHint: { fontFamily: F.r, fontSize: 11, color: '#c9b48a', textAlign: 'center' },
});
const fg = StyleSheet.create({
  box: { flexDirection: 'row', gap: 1, backgroundColor: '#6b461266', borderWidth: 1, borderColor: C.brown, borderRadius: 5, overflow: 'hidden',
    boxShadow: '0 2px 0 #6b461255, 0 3px 6px #00000033' },
  grid: { flex: 1, gap: 1 },
  row: { flexDirection: 'row', gap: 1 },
  cell: { backgroundColor: '#efdfb8', alignItems: 'center', justifyContent: 'center', paddingVertical: 8, paddingHorizontal: 3, boxShadow: 'inset 0 1px 0 #ffffffaa, inset 0 -1px 0 #6b461222' },
  random: { width: 58 },
  flex: { flex: 1 },
  on: { backgroundColor: '#3a2410', boxShadow: 'inset 0 2px 5px #000000aa, inset 0 0 0 1px #c9a24a55' },
  text: { fontFamily: F.b, fontSize: 12, color: C.ink },
  textOn: { color: C.gold },
});
const db = StyleSheet.create({
  side: { backgroundColor: '#5a3a1414', borderWidth: 1, borderColor: '#6b461266', borderRadius: 6, padding: 9, marginBottom: 12,
    boxShadow: 'inset 0 2px 6px #00000033, 0 1px 0 #fff8e6aa' },
  chip: { paddingHorizontal: 9, paddingVertical: 5, borderRadius: 4, borderWidth: 1, borderColor: '#6b461299', maxWidth: 130, backgroundColor: '#f6e8c8',
    boxShadow: '0 1px 0 #6b461255, inset 0 1px 0 #ffffffaa' },
  chipOn: { backgroundColor: '#3a2410', borderColor: '#c9a24a', boxShadow: 'inset 0 2px 4px #000000aa' },
  chipText: { fontFamily: F.b, fontSize: 11, color: C.ink },
  name: { fontFamily: F.x, fontSize: 14, color: C.ink, borderWidth: 1, borderColor: C.brown, backgroundColor: '#fffaf0', paddingHorizontal: 8, paddingVertical: 3, borderRadius: 4, marginVertical: 5,
    boxShadow: 'inset 0 2px 4px #00000040' },
  curve: { flexDirection: 'row', alignItems: 'flex-end', gap: 4, height: 34, marginTop: 6 },
  bar: { width: 17, height: '100%', justifyContent: 'flex-end', alignItems: 'center' },
  barFill: { width: 12, backgroundColor: '#8a5a1c', borderRadius: 2, borderWidth: 1, borderColor: '#4a2a0c', boxShadow: 'inset 0 1px 0 #ffffff44' },
  barLabel: { fontFamily: F.latin, fontSize: 8, color: C.ink2 },
  count: { marginLeft: 'auto', fontFamily: F.latin, fontWeight: '700', fontSize: 19, color: C.ink },
  idRow: { flexDirection: 'row', alignItems: 'center', gap: 6 },
  factionBtn: { flex: 1, flexDirection: 'row', alignItems: 'center', gap: 5, paddingHorizontal: 7, paddingVertical: 5, borderRadius: 5, borderWidth: 1.5, borderColor: '#b8862e',
    boxShadow: '0 0 0 1px #2a1606, 0 3px 6px #00000066, inset 0 1px 0 #ffffff33' },
  factionEmblem: { width: 18, height: 18 },
  factionText: { flex: 1, fontFamily: F.x, fontSize: 13, color: C.gold },
  factionCaret: { fontFamily: F.b, fontSize: 10, color: '#f3d98bcc' },
  pickBg: { flex: 1, backgroundColor: '#000000d0', alignItems: 'center', justifyContent: 'center' },
  pickTitle: { fontFamily: F.x, fontSize: 20, color: C.gold, letterSpacing: 4 },
  pickSub: { fontFamily: F.r, fontSize: 11, color: '#c9b48a', marginTop: 4, marginBottom: 14 },
  pickGrid: { flexDirection: 'row', flexWrap: 'wrap', width: 3 * 150 + 2 * 10, gap: 10 },
  pickCell: { width: 150, height: 92, alignItems: 'center', justifyContent: 'center', borderRadius: 5, borderWidth: 1.5, borderColor: '#b8862e',
    boxShadow: '0 0 0 1px #2a1606, 0 6px 12px #000000a0, inset 0 1px 0 #ffffff33' },
  pickOn: { borderColor: '#f3d98b', boxShadow: '0 0 0 1px #2a1606, 0 0 16px #f3d98b88, 0 6px 12px #000000a0' },
  pickEmblem: { width: 30, height: 30, marginBottom: 4 },
  pickName: { fontFamily: F.x, fontSize: 14, color: C.gold },
  pickDeck: { fontFamily: F.r, fontSize: 10.5, color: '#e6d3a8', marginTop: 2 },
  list: { flex: 1, marginTop: 6, borderTopWidth: 1, borderTopColor: '#6b461244' },
  row: { flexDirection: 'row', alignItems: 'center', gap: 7, paddingVertical: 2.5, paddingHorizontal: 5, marginTop: 2.5, borderRadius: 4, backgroundColor: '#2a1a0a',
    borderWidth: 1, borderColor: '#000', boxShadow: 'inset 0 1px 0 #ffffff1f, 0 2px 3px #00000055' },
  rowCost: { width: 18, height: 18, lineHeight: 17, borderRadius: 9, overflow: 'hidden', textAlign: 'center', fontFamily: F.latin, fontWeight: '700', fontSize: 11.5,
    color: '#fff', backgroundColor: '#1f4f8a', borderWidth: 1, borderColor: '#bfe3ff99' },
  rowName: { flex: 1, fontFamily: F.b, fontSize: 11.5, color: '#f3e8cc' },
  rowN: { fontFamily: F.latin, fontSize: 11, color: C.gold },
  empty: { fontFamily: F.r, fontSize: 11, color: C.ink2, marginTop: 10, lineHeight: 16 },
  problem: { fontFamily: F.b, fontSize: 10, color: '#8e1b17', marginTop: 4 },
  n: { position: 'absolute', right: 2, top: '44%', fontFamily: F.latin, fontWeight: '700', fontSize: 12, color: C.gold, backgroundColor: '#2a1606', paddingHorizontal: 6, paddingVertical: 1, borderRadius: 8, overflow: 'hidden' },
  toast: { position: 'absolute', bottom: 24, alignSelf: 'center', backgroundColor: '#2a1606ee', paddingHorizontal: 18, paddingVertical: 9, borderRadius: 4, borderWidth: 1, borderColor: C.gold2 },
  toastText: { fontFamily: F.b, fontSize: 13, color: C.gold },
});
