import { useEffect, useState } from 'react';
import { StatusBar } from 'expo-status-bar';
import { Linking, StyleSheet, Text, View } from 'react-native';
import { useFonts as useNativeFonts } from 'expo-font';
import * as ScreenOrientation from 'expo-screen-orientation';
import { NavigationBar } from 'expo-navigation-bar';
import { GestureHandlerRootView } from 'react-native-gesture-handler';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import { useFonts as useSkiaFonts } from '@shopify/react-native-skia';
import { FONT_SOURCES, setFontProvider } from './src/gfx/text';
import { Menu } from './src/screens/Menu';
import { VersusSetup, DeckBuilder, type VersusChoice } from './src/screens/Decks';
import { Collection, Credits } from './src/screens/Library';
import { StoryMap, Dialogue } from './src/screens/Story';
import { Battle } from './src/screens/Battle';
import { CHAPTERS, DECKS, type Chapter, type Difficulty, type Setup } from './src/game/shared';
import { loadData, markCleared, recordResult } from './src/game/storage';
import { setMood } from './src/game/sound';
import { TUTORIAL_ID, TUTORIAL_SETUP, TUTORIAL_TITLE, TUTORIAL_GOAL } from '@meb/core/tutorial/tutorial';

// A game has one linear flow of full-screen scenes, so navigation is a small state machine rather than a router.
type Screen =
  | { k: 'menu' } | { k: 'versus' } | { k: 'decks'; back: 'menu' | 'versus' } | { k: 'collection' } | { k: 'credits' }
  | { k: 'story' } | { k: 'intro'; ch: Chapter } | { k: 'outro'; ch: Chapter }
  | { k: 'battle'; setup: Setup; diff: Difficulty; ch?: Chapter; tutorial?: boolean; key: number; autoplay?: boolean };

export default function App() {
  const [nativeFonts] = useNativeFonts({
    Myeongjo: FONT_SOURCES.Myeongjo[0],
    'Myeongjo-Bold': FONT_SOURCES.Myeongjo[1],
    'Myeongjo-ExtraBold': FONT_SOURCES.Myeongjo[2],
    Cinzel: FONT_SOURCES.Cinzel[0],
  });
  const skiaFonts = useSkiaFonts(FONT_SOURCES);
  if (skiaFonts) setFontProvider(skiaFonts);
  const [loaded, setLoaded] = useState(false);
  const [screen, setScreen] = useState<Screen>({ k: 'menu' });

  useEffect(() => {
    ScreenOrientation.lockAsync(ScreenOrientation.OrientationLock.LANDSCAPE).catch(() => {});
    loadData().then(() => setLoaded(true));
  }, []);

  const startVersus = (c: VersusChoice, autoplay = false) => {
    const first = c.first === 'random' ? (Math.random() < 0.5 ? 0 : 1) : c.first;
    setScreen({ k: 'battle', diff: c.difficulty, key: Date.now(), autoplay,
      setup: { heroes: [c.me.hero, c.foe.hero], decks: [c.me.cards, c.foe.cards], first, heroHp: [c.hp, c.hp] } });
  };
  const startTutorial = () => setScreen({ k: 'battle', diff: 'easy', tutorial: true, key: Date.now(), setup: TUTORIAL_SETUP });
  const startChapter = (ch: Chapter, autoplay = false) =>
    setScreen({ k: 'battle', diff: ch.ai, ch, key: Date.now(), autoplay, setup: { ...ch.setup, storyId: ch.id, first: 0 } });

  // development shortcuts: `?auto=battle|demo&me=<deck>&foe=<deck>`, `?auto=chapter&ch=<id>` (AI plays it),
  // `?auto=intro&ch=<id>`, `?auto=<screen>`
  useEffect(() => {
    if (!__DEV__ || !loaded) return;
    const go = (url: string | null | undefined) => {
      if (!url) return;
      const q = new URL(url.replace(/^exps?:\/\//, 'http://')).searchParams;
      const auto = q.get('auto');
      const ch = CHAPTERS.find((c) => c.id === q.get('ch')) ?? CHAPTERS[0];
      if (auto === 'battle' || auto === 'demo') {
        const me = DECKS.find((d) => d.id === q.get('me')) ?? DECKS[0];
        const foe = DECKS.find((d) => d.id === q.get('foe')) ?? DECKS[2];
        startVersus({ me: { hero: me.heroes[0], cards: me.cards }, foe: { hero: foe.heroes[0], cards: foe.cards }, difficulty: 'normal', first: 0, hp: 30 }, auto === 'demo');
      } else if (auto === 'chapter') startChapter(ch, true);
      else if (auto === 'tutorial') startTutorial();
      else if (auto === 'intro') setScreen({ k: 'intro', ch });
      else if (auto === 'decks') setScreen({ k: 'decks', back: 'menu' });
      else if (auto && ['menu', 'versus', 'collection', 'credits', 'story'].includes(auto)) setScreen({ k: auto } as Screen);
    };
    Linking.getInitialURL().then(go);
    const sub = Linking.addEventListener('url', (e) => go(e.url));
    return () => sub.remove();
  }, [loaded]);

  useEffect(() => { if (screen.k !== 'battle' && loaded) setMood('calm'); }, [screen.k, loaded]);

  let body: React.ReactNode;
  if (!nativeFonts || !skiaFonts || !loaded) body = <View style={styles.loading}><Text style={styles.loadingText}>가운데땅 전투</Text></View>;
  else switch (screen.k) {
    case 'menu': body = <Menu go={(t) => (t === 'tutorial' ? startTutorial() : setScreen(t === 'decks' ? { k: 'decks', back: 'menu' } : { k: t } as Screen))} />; break;
    case 'versus': body = <VersusSetup onBack={() => setScreen({ k: 'menu' })} onStart={(c) => startVersus(c)} onDecks={() => setScreen({ k: 'decks', back: 'versus' })} />; break;
    case 'decks': { const back = screen.back; body = <DeckBuilder onBack={() => setScreen({ k: back })} />; break; }
    case 'collection': body = <Collection onBack={() => setScreen({ k: 'menu' })} />; break;
    case 'credits': body = <Credits onBack={() => setScreen({ k: 'menu' })} />; break;
    case 'story': body = <StoryMap onBack={() => setScreen({ k: 'menu' })} onPick={(ch) => setScreen({ k: 'intro', ch })} />; break;
    case 'intro': { const ch = screen.ch; body = <Dialogue key={'i' + ch.id} lines={ch.intro} bg={ch.art} title={`제${ch.num}장 · ${ch.title}`} onDone={() => startChapter(ch)} />; break; }
    case 'outro': { const ch = screen.ch; body = <Dialogue key={'o' + ch.id} lines={ch.outro} bg={ch.art} title={`제${ch.num}장 · ${ch.title}`} onDone={() => setScreen({ k: 'story' })} />; break; }
    case 'battle': {
      const s = screen;
      body = (
        <Battle key={s.key} setup={s.setup} difficulty={s.diff} autoplay={s.autoplay}
          title={s.ch ? `제${s.ch.num}장 · ${s.ch.title}` : s.tutorial ? TUTORIAL_TITLE : undefined}
          goal={s.ch?.goal ?? (s.tutorial ? TUTORIAL_GOAL : undefined)}
          tutorial={s.tutorial}
          winText={s.tutorial ? '훈련을 마쳤습니다! 이제 스토리와 1인 대전에서 솜씨를 보여 주세요.' : undefined}
          onExit={(r) => {
            if (s.tutorial) {
              if (r === 'retry') { setScreen({ ...s, key: Date.now() }); return; }
              if (r === 'win') markCleared(TUTORIAL_ID);
              setScreen({ k: 'menu' });
              return;
            }
            if (r === 'retry') { if (!s.ch) recordResult(false); setScreen({ ...s, key: Date.now() }); return; }
            if (!s.ch && r !== 'quit') recordResult(r === 'win');
            if (!s.ch && r === 'quit') recordResult(false);
            if (s.ch) {
              if (r === 'win') { recordResult(true); markCleared(s.ch.id); setScreen({ k: 'outro', ch: s.ch }); }
              else setScreen({ k: 'story' });
            } else setScreen({ k: 'versus' });
          }} />
      );
      break;
    }
  }
  return (
    <SafeAreaProvider>
      <GestureHandlerRootView style={styles.root}>
        <StatusBar hidden />
        {/* full-screen game on Android: the navigation bar hides (a swipe from the edge brings it back briefly) */}
        <NavigationBar hidden style="light" />
        {body}
      </GestureHandlerRootView>
    </SafeAreaProvider>
  );
}

const styles = StyleSheet.create({
  root: { flex: 1, backgroundColor: '#0d0906' },
  loading: { flex: 1, alignItems: 'center', justifyContent: 'center' },
  loadingText: { color: '#c9a24a', fontSize: 20, letterSpacing: 6 },
});
