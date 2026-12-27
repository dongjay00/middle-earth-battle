import { useEffect, useState } from 'react';
import { Stage } from './Stage';
import { SvgDefs } from './CardFrame';
import Battle from './Battle';
import { MainMenu, StoryMap, Dialogue, Collection, Credits } from './Screens';
import { VersusSetup, DeckBuilder, type VersusChoice } from './Versus';
import type { Chapter } from '@meb/core/story/chapters';
import type { Difficulty } from '@meb/core/ai/ai';
import type { Setup } from '@meb/core/engine/engine';
import { loadCredits } from './art';
import { markCleared, recordResult } from './progress';
import { sfx, setMood } from './sound';
import { TUTORIAL_ID, TUTORIAL_SETUP, TUTORIAL_TITLE, TUTORIAL_GOAL } from '@meb/core/tutorial/tutorial';

type Screen =
  | { k: 'menu' }
  | { k: 'versus' }
  | { k: 'decks' }
  | { k: 'story' }
  | { k: 'collection' }
  | { k: 'credits' }
  | { k: 'intro'; ch: Chapter }
  | { k: 'outro'; ch: Chapter }
  | { k: 'battle'; setup: Setup; diff: Difficulty; ch?: Chapter; tutorial?: boolean; key: number };

export default function App() {
  const [screen, setScreen] = useState<Screen>({ k: 'menu' });
  const [ready, setReady] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);
  useEffect(() => { loadCredits().then(() => setReady(true)); }, []);
  useEffect(() => {
    // browsers only allow audio after a user gesture
    const go = () => setMood(screen.k === 'battle' ? 'battle' : 'calm');
    addEventListener('pointerdown', go, { once: true });
    if (ready) go();
    return () => removeEventListener('pointerdown', go);
  }, [screen.k, ready]); // eslint-disable-line
  if (!ready) return <Stage><div className="loading">가운데땅으로 가는 길…</div></Stage>;

  const startVersus = (c: VersusChoice) => {
    const first = c.first === 'random' ? (Math.random() < 0.5 ? 0 : 1) : c.first;
    setScreen({ k: 'battle', diff: c.difficulty, key: Date.now(),
      setup: { heroes: [c.me.hero, c.foe.hero], decks: [c.me.cards, c.foe.cards], first, heroHp: [c.hp, c.hp] } });
  };

  const startChapter = (ch: Chapter) => {
    setScreen({ k: 'battle', diff: ch.ai, ch, key: Date.now(), setup: { ...ch.setup, storyId: ch.id, first: 0 } });
  };

  let body: React.ReactNode = null;
  switch (screen.k) {
    case 'menu':
      body = <MainMenu go={(k) => {
        if (k === 'tutorial') { setScreen({ k: 'battle', diff: 'easy', tutorial: true, key: Date.now(), setup: TUTORIAL_SETUP }); return; }
        if (k === 'online') { setNotice('온라인 대전은 다음 업데이트에서 열립니다. 지금은 스토리와 1인 대전을 즐겨 주세요!'); return; }
        setScreen({ k } as Screen);
      }} />;
      break;
    case 'versus': body = <VersusSetup onBack={() => setScreen({ k: 'menu' })} onStart={startVersus} onDecks={() => setScreen({ k: 'decks' })} />; break;
    case 'decks': body = <DeckBuilder onBack={() => setScreen({ k: 'versus' })} />; break;
    case 'collection': body = <Collection onBack={() => setScreen({ k: 'menu' })} />; break;
    case 'credits': body = <Credits onBack={() => setScreen({ k: 'menu' })} />; break;
    case 'story': body = <StoryMap onBack={() => setScreen({ k: 'menu' })} onPick={(ch) => setScreen({ k: 'intro', ch })} />; break;
    case 'intro':
      body = <Dialogue key={'i' + screen.ch.id} lines={screen.ch.intro} bg={screen.ch.art} title={`제${screen.ch.num}장 · ${screen.ch.title}`} onDone={() => startChapter(screen.ch)} />;
      break;
    case 'outro':
      body = <Dialogue key={'o' + screen.ch.id} lines={screen.ch.outro} bg={screen.ch.art} title={`제${screen.ch.num}장 · ${screen.ch.title}`} onDone={() => setScreen({ k: 'story' })} />;
      break;
    case 'battle': {
      const ch = screen.ch;
      body = (
        <Battle
          key={screen.key}
          setup={screen.setup}
          difficulty={screen.diff}
          title={ch ? `제${ch.num}장 · ${ch.title}` : screen.tutorial ? TUTORIAL_TITLE : undefined}
          goal={ch?.goal ?? (screen.tutorial ? TUTORIAL_GOAL : undefined)}
          tutorial={screen.tutorial}
          winText={screen.tutorial ? '훈련을 마쳤습니다! 이제 스토리와 1인 대전에서 솜씨를 보여 주세요.' : undefined}
          onEnd={(r) => {
            if (screen.tutorial) {
              if (r === 'retry') { setScreen({ ...screen, key: Date.now() }); return; }
              if (r === 'win') markCleared(TUTORIAL_ID);
              setScreen({ k: 'menu' });
              return;
            }
            if (r === 'retry') { recordResult(false); setScreen({ ...screen, key: Date.now() }); return; }
            if (r !== 'quit') recordResult(r === 'win');
            if (ch) {
              if (r === 'win') { markCleared(ch.id); setScreen({ k: 'outro', ch }); }
              else if (r === 'lose') { setScreen({ k: 'story' }); }
              else setScreen({ k: 'story' });
            } else setScreen({ k: r === 'quit' ? 'menu' : 'versus' });
          }}
        />
      );
      break;
    }
  }
  return (
    <Stage>
      <SvgDefs />
      {body}
      {notice && (
        <div className="modal" onClick={() => { sfx.click(); setNotice(null); }}>
          <div className="modal-box notice"><p>{notice}</p><button className="btn-primary">확인</button></div>
        </div>
      )}
    </Stage>
  );
}
