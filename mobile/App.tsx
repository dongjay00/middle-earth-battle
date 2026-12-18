import { useEffect, useState } from 'react';
import { StatusBar } from 'expo-status-bar';
import { Linking, StyleSheet, Text, View } from 'react-native';
import { useFonts as useNativeFonts } from 'expo-font';
import * as ScreenOrientation from 'expo-screen-orientation';
import { GestureHandlerRootView } from 'react-native-gesture-handler';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import { useFonts as useSkiaFonts } from '@shopify/react-native-skia';
import { FONT_SOURCES, setFontProvider } from './src/gfx/text';
import { Menu, VersusSetup, type VersusPick } from './src/screens/Menu';
import { DECKS } from './src/game/shared';
import { Battle } from './src/screens/Battle';
import type { Setup } from './src/game/shared';

type Screen =
  | { k: 'menu' }
  | { k: 'versus' }
  | { k: 'battle'; setup: Setup; pick: VersusPick; key: number; autoplay?: boolean };

export default function App() {
  const [nativeFonts] = useNativeFonts({
    Myeongjo: FONT_SOURCES.Myeongjo[0],
    'Myeongjo-Bold': FONT_SOURCES.Myeongjo[1],
    'Myeongjo-ExtraBold': FONT_SOURCES.Myeongjo[2],
    Cinzel: FONT_SOURCES.Cinzel[0],
  });
  const skiaFonts = useSkiaFonts(FONT_SOURCES);
  if (skiaFonts) setFontProvider(skiaFonts);
  const [screen, setScreen] = useState<Screen>({ k: 'menu' });

  useEffect(() => { ScreenOrientation.lockAsync(ScreenOrientation.OrientationLock.LANDSCAPE).catch(() => {}); }, []);

  // development shortcut: open the app with `?auto=battle&me=<deck>&foe=<deck>` (or `?auto=versus`) to jump in
  useEffect(() => {
    if (!__DEV__) return;
    const go = (url: string | null | undefined) => {
      if (!url) return;
      const q = new URL(url.replace(/^exp(s)?:\/\//, 'http://')).searchParams;
      const auto = q.get('auto');
      if (auto === 'versus') setScreen({ k: 'versus' });
      if (auto === 'battle' || auto === 'demo') {
        const me = DECKS.find((d) => d.id === q.get('me')) ?? DECKS[0];
        const foe = DECKS.find((d) => d.id === q.get('foe')) ?? DECKS[2];
        startBattle({ me, myHero: me.heroes[0], foe, foeHero: foe.heroes[0], difficulty: 'normal' }, auto === 'demo');
      }
    };
    Linking.getInitialURL().then(go);
    const sub = Linking.addEventListener('url', (e) => go(e.url));
    return () => sub.remove();
  }, []);

  const startBattle = (pick: VersusPick, autoplay = false) => setScreen({
    k: 'battle', pick, key: Date.now(), autoplay,
    setup: { heroes: [pick.myHero, pick.foeHero], decks: [pick.me.cards, pick.foe.cards], first: Math.random() < 0.5 ? 0 : 1 },
  });

  let body: React.ReactNode;
  if (!nativeFonts || !skiaFonts) body = <View style={styles.loading}><Text style={styles.loadingText}>가운데땅 전투</Text></View>;
  else if (screen.k === 'menu') body = <Menu onVersus={() => setScreen({ k: 'versus' })} />;
  else if (screen.k === 'versus') body = <VersusSetup onBack={() => setScreen({ k: 'menu' })} onStart={startBattle} />;
  else {
    const s = screen;
    body = (
      <Battle key={s.key} setup={s.setup} difficulty={s.pick.difficulty} autoplay={s.autoplay}
        onExit={(r) => (r === 'retry' ? startBattle(s.pick) : setScreen({ k: 'versus' }))} />
    );
  }
  return (
    <SafeAreaProvider>
      <GestureHandlerRootView style={styles.root}>
        <StatusBar hidden />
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
