// Performance baseline of the 1.x battle screen: a full 7 v 7 board that keeps fighting on its own.
// Dev server only (vite build ships index.html alone). Open /bench.html and read window.__frames.
import { createRoot } from 'react-dom/client';
import '@meb/core/engine/cards';
import '@meb/core/engine/cards2';
import '@meb/core/engine/cards3';
import '@meb/core/story/chapters';
import './styles.css';
import Battle from './ui/Battle';
import { SvgDefs } from './ui/CardFrame';
import { Stage } from './ui/Stage';
import { loadCredits } from './ui/art';
import { deckById } from '@meb/core/engine/decks';

const mine = ['gondor_soldier', 'tower_guard', 'boromir', 'eowyn', 'faramir', 'gimli', 'eagle'];
const theirs = ['mordor_orc', 'morannon_guard', 'olog_hai', 'gothmog', 'shagrat', 'nazgul', 'gorbag'];
const frames: number[] = [];
(window as unknown as { __frames: number[] }).__frames = frames;
let last = performance.now();
const tick = (t: number) => { frames.push(t - last); last = t; requestAnimationFrame(tick); };
requestAnimationFrame(tick);
// the space bar ends my turn, so the AI side always has something to do
setInterval(() => dispatchEvent(new KeyboardEvent('keydown', { key: ' ' })), 400);

loadCredits().then(() => createRoot(document.getElementById('root')!).render(
  <Stage><SvgDefs />
    <Battle difficulty="normal" onEnd={() => location.reload()} setup={{
      heroes: ['aragorn', 'witchking'], decks: [deckById('gondor').cards, deckById('mordor').cards],
      startBoard: [mine, theirs], heroHp: [400, 400], seed: 7, first: 1,
    }} />
  </Stage>,
));
