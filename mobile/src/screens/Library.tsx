// 카드 도감 (collection) and 그림 출처 (art credits).
import { useMemo, useState } from 'react';
import { FlatList, Image, Linking, Pressable, ScrollView, StyleSheet, Text, View, useWindowDimensions } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';
import { CARDS, FACTION_NAME } from '../game/shared';
import { ART } from '../assets/registry';
import credits from '../../assets/art/credits.json';
import { CardModal, CardThumb, C, F, Header, Page, Seg } from './ui';
import { sfx } from '../game/sound';

const TABS = ['all', 'gondor', 'elves', 'mordor', 'isengard', 'dwarves', 'shire', 'neutral'] as const;
const EXTRA = ['one_ring', 'black_arrow', 'white_gandalf', 'kili'];

export function Collection({ onBack }: { onBack: () => void }) {
  const [tab, setTab] = useState<(typeof TABS)[number]>('all');
  const [big, setBig] = useState<string | null>(null);
  const { width } = useWindowDimensions();
  const ins = useSafeAreaInsets();
  const all = useMemo(() => Object.values(CARDS)
    .filter((c) => !c.story && (!c.token || EXTRA.includes(c.id)))
    .sort((a, b) => a.cost - b.cost || a.name.localeCompare(b.name)), []);
  const list = tab === 'all' ? all : all.filter((c) => c.faction === tab);
  const inner = width - Math.max(ins.left, 10) - Math.max(ins.right, 10) - 24;
  const cols = Math.max(5, Math.floor(inner / 104));
  const cw = Math.floor(inner / cols) - 6;
  return (
    <Page>
      <Header title="카드 도감" sub={`${list.length}장 · 카드를 누르면 크게 봅니다`} onBack={onBack} />
      <View style={{ paddingHorizontal: 18, paddingBottom: 6 }}>
        <Seg small items={TABS.map((t) => ({ v: t, label: t === 'all' ? '전체' : FACTION_NAME[t] }))} value={tab} onChange={setTab} />
      </View>
      <FlatList
        key={cols}
        data={list}
        numColumns={cols}
        keyExtractor={(c) => c.id}
        contentContainerStyle={{ paddingHorizontal: 12, paddingBottom: 20 }}
        initialNumToRender={cols * 2}
        windowSize={5}
        renderItem={({ item }) => (
          <Pressable onPress={() => { sfx('page'); setBig(item.id); }} style={{ margin: 3 }}>
            <CardThumb cardId={item.id} width={cw} />
          </Pressable>
        )}
      />
      <CardModal cardId={big} onClose={() => setBig(null)} />
    </Page>
  );
}

type Credit = { title: string; artist: string; license: string; source: string };
export function Credits({ onBack }: { onBack: () => void }) {
  const byArtist = useMemo(() => {
    const m = new Map<string, (Credit & { key: string })[]>();
    Object.entries(credits as Record<string, Credit>).forEach(([key, c]) => {
      if (!ART[key]) return;
      const a = c.artist || '작자 미상';
      if (!m.has(a)) m.set(a, []);
      m.get(a)!.push({ ...c, key });
    });
    return [...m.entries()].sort((a, b) => b[1].length - a[1].length);
  }, []);
  return (
    <Page>
      <Header title="그림 출처" sub="모든 삽화는 위키미디어 커먼즈의 퍼블릭 도메인 작품입니다" onBack={onBack} />
      <ScrollView contentContainerStyle={{ paddingHorizontal: 20, paddingBottom: 24 }}>
        <Text style={s.note}>
          이 게임은 J.R.R. 톨킨의 『호빗』과 『반지의 제왕』에 바치는 <Text style={{ fontFamily: F.x }}>비상업적 팬 프로젝트</Text>입니다.
          작품 속 이름과 이야기에 대한 권리는 톨킨 재단과 각 권리자에게 있습니다. 카드 그림은 귀스타브 도레, 아서 래컴, 하워드 파일,
          욘 바우에르, 테오도르 키텔센 등 저작권이 만료된 19~20세기 초 화가들의 작품을 가져와 다듬었습니다. 지도는 Ian Alexander의
          「Sketch Map of Middle-earth」(CC BY-SA 4.0)를 바탕으로 했습니다. 글꼴은 나눔명조와 Cinzel(SIL OFL)입니다.
        </Text>
        {byArtist.map(([artist, items]) => (
          <View key={artist} style={{ marginTop: 14 }}>
            <Text style={s.artist}>{artist} <Text style={s.count}>{items.length}점</Text></Text>
            <View style={s.items}>
              {items.map((it) => (
                <Pressable key={it.key} style={s.item} onPress={() => it.source && Linking.openURL(it.source)}>
                  <Image source={ART[it.key]} style={s.thumb} />
                  <Text style={s.title} numberOfLines={2}>{it.title}</Text>
                </Pressable>
              ))}
            </View>
          </View>
        ))}
      </ScrollView>
    </Page>
  );
}

const s = StyleSheet.create({
  note: { fontFamily: F.r, fontSize: 12, lineHeight: 19, color: C.ink, backgroundColor: '#fff5', padding: 12, borderRadius: 4, borderWidth: 1, borderColor: '#6b461244' },
  artist: { fontFamily: F.x, fontSize: 15, color: C.ink, borderBottomWidth: 1, borderBottomColor: '#6b461255', paddingBottom: 4 },
  count: { fontFamily: F.r, fontSize: 11, color: C.ink2 },
  items: { flexDirection: 'row', flexWrap: 'wrap', gap: 8, marginTop: 8 },
  item: { width: 96 },
  thumb: { width: 96, height: 64, borderRadius: 3, backgroundColor: '#0002' },
  title: { fontFamily: F.r, fontSize: 9.5, color: C.ink2, marginTop: 3 },
});
