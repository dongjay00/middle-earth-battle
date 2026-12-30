// Records games from the 1.x TypeScript engine, so that the Rust rules can be checked against it
// event by event. Players act at random and decks hold any cards, to reach what the AI never would.
//   bun crates/domain/tests/fixtures/parity.ts > crates/domain/tests/fixtures/parity.jsonl
import '../../../../packages/core/src/engine/cards';
import '../../../../packages/core/src/engine/cards2';
import '../../../../packages/core/src/engine/cards3';
import { CARDS, HEROES } from '../../../../packages/core/src/engine/ops';
import { applyAction, createGame, legalActions, type Setup } from '../../../../packages/core/src/engine/engine';
import { CHAPTERS } from '../../../../packages/core/src/story/chapters';
import { DECKS } from '../../../../packages/core/src/engine/decks';
import { poolFor } from '../../../../packages/core/src/engine/deckrules';
import { chooseAction } from '../../../../packages/core/src/ai/ai';
import type { Action, GameState, Ref, StampedEvent } from '../../../../packages/core/src/engine/types';

let seed = 20261231;
const rnd = (n: number) => { seed = (Math.imul(seed, 1103515245) + 12345) & 0x7fffffff; return Math.floor((seed / 0x80000000) * n); };

const KW = ['guard', 'charge', 'rush', 'ward', 'stealth', 'poison'];
const ref = (r?: Ref | null) => (!r ? '-' : r.kind === 'hero' ? `h${r.player}` : `u${r.uid}`);
const b = (x: unknown) => (x ? 1 : 0);

/** One line per state; `rng` is left out of the snapshots in the middle of an action. */
function state(s: GameState, rng: boolean): string {
  const pl = s.players.map((p) => [
    p.hero.heroId, p.hero.hp, p.hero.maxHp, p.hero.armor, b(p.hero.powerUsed), p.hope, p.maxHope, p.corruption, p.fatigue, p.cardsPlayedThisTurn,
    p.deck.map((c) => `${c.uid}${c.cardId}${c.costMod ?? 0}`).join(','), p.hand.map((c) => `${c.uid}${c.cardId}${c.costMod ?? 0}`).join(','),
    p.board.map((u) => `${u.uid}${u.cardId}${u.owner}/${u.atk}/${u.hp}/${u.maxHp}/${KW.filter((k) => u.keywords.includes(k as never))}/${b(u.sleeping)}${u.attacksMade}${b(u.stunned)}${b(u.buffed)}`).join(','),
    p.location ? `${p.location.uid}${p.location.cardId}${p.location.turnsLeft}` : '-',
  ].join(' ')).join('|');
  return `${s.active} ${s.turn} ${s.nextUid} ${s.winner ?? '-'} ${s.turnsTaken} ${rng ? s.rng >>> 0 : ''}|${pl}`;
}
function event({ ev: e }: StampedEvent): string {
  switch (e.t) {
    case 'start': return `start ${e.first}`;
    case 'turn': case 'corrupted': return `${e.t} ${e.player}`;
    case 'draw': return `draw ${e.player} ${e.uid} ${b(e.burned)}`;
    case 'fatigue': case 'armor': return `${e.t} ${e.player} ${e.amount}`;
    case 'play': return `play ${e.player} ${e.uid} ${e.cardId} ${ref(e.target)}`;
    case 'summon': case 'death': return `${e.t} ${e.player} ${e.uid} ${e.cardId}`;
    case 'attack': return `attack ${ref(e.src)} ${ref(e.dst)}`;
    case 'damage': return `damage ${ref(e.target)} ${e.amount} ${ref(e.source)} ${b(e.blocked)}`;
    case 'heal': return `heal ${ref(e.target)} ${e.amount}`;
    case 'buff': return `buff ${e.uid} ${e.atk} ${e.hp}`;
    case 'keyword': return `keyword ${e.uid} ${e.kw}`;
    case 'stun': case 'trigger': return `${e.t} ${e.uid}`;
    case 'bounce': return `bounce ${e.uid} ${e.player}`;
    case 'steal': return `steal ${e.uid} ${e.from}`;
    case 'discard': case 'location': case 'locationEnd': return `${e.t} ${e.player} ${e.cardId}`;
    case 'corruption': return `corruption ${e.player} ${e.amount} ${e.total}`;
    case 'power': return `power ${e.player} ${ref(e.target)}`;
    case 'projectile': return `projectile ${ref(e.from)} ${ref(e.to)} ${e.style}`;
    case 'aoe': return `aoe ${e.player} ${e.style}`;
    case 'banner': return `banner ${e.text} ${e.sub ?? ''}`;
    case 'gameover': return `gameover ${e.winner} ${b(e.reason)}`;
  }
}
/** 2.0 reports only corruption that was really removed, so removals are not compared (the totals are, in the states). */
const compared = ({ ev }: StampedEvent) => !(ev.t === 'corruption' && ev.amount < 0);

function fnv(text: string): string {
  let h = 0x811c9dc5;
  for (const x of new TextEncoder().encode(text)) h = Math.imul(h ^ x, 0x01000193);
  return (h >>> 0).toString(36);
}
/** 1.x sometimes took this snapshot just before the location went away, 2.0 always takes it after. */
const snapshot = (e: StampedEvent) => (e.ev.t === 'locationEnd' ? '' : state(e.after, false));
const digest = (evs: StampedEvent[], s: GameState) =>
  fnv([...evs.filter(compared).map((e) => `${event(e)} => ${snapshot(e)}`), state(s, true)].join('\n'));
const act = (a: Action) => {
  if (a.type === 'end') return 'e';
  if (a.type === 'power') return `w${ref(a.target)}`;
  if (a.type === 'attack') return `a${a.attacker} ${ref(a.target)}`;
  return `p${a.uid} ${ref(a.target)} ${a.pos ?? '-'}`;
};

function record(setup: Setup, extra: object) {
  const r = createGame(setup);
  let s = r.state;
  const steps = [`start ${digest(r.events, s)}`];
  // `legal` ties down not only what happens but also what may be done
  while (s.winner === null && steps.length < 400) {
    const legal = legalActions(s);
    const busy = legal.slice(0, -1);
    const a = busy.length && rnd(8) ? busy[rnd(busy.length)] : legal[legal.length - 1];
    const n = applyAction(s, a);
    steps.push(`${act(a)} ${fnv(legal.map(act).join(','))} ${digest(n.events, n.state)}`);
    s = n.state;
  }
  console.log(JSON.stringify({ ...extra, seed: setup.seed, first: setup.first, steps }));
}

const cards = Object.keys(CARDS), heroes = Object.keys(HEROES);
let next = 0; // every card and hero takes its turn
for (let g = 0; g < 160; g++) {
  const deck = () => Array.from({ length: 24 }, () => cards[rnd(3) ? next++ % cards.length : rnd(cards.length)]);
  const h: [string, string] = [heroes[g % heroes.length], heroes[rnd(heroes.length)]];
  const d: [string[], string[]] = [deck(), deck()];
  record({ heroes: h, decks: d, seed: 5000 + g, first: (g & 1) as 0 | 1 }, { heroes: h, decks: d.map((x) => x.join(' ')) });
}
for (const ch of CHAPTERS) for (const n of [1, 2]) record({ ...ch.setup, storyId: ch.id, seed: 9000 + n, first: 0 }, { story: ch.id });

// what the hard AI plays, and the order of the deck editor
for (const [i, d] of DECKS.entries()) {
  const foe = DECKS[(i + 2) % DECKS.length];
  let { state: s } = createGame({ heroes: [d.hero, foe.hero], decks: [d.cards, foe.cards], seed: 7000 + i, first: 0 });
  const moves: string[] = [];
  while (s.winner === null) { const a = chooseAction(s, 'hard'); moves.push(act(a)); s = applyAction(s, a).state; }
  console.log(JSON.stringify({ hard: [d.id, foe.id], seed: 7000 + i, moves, pool: poolFor(d.faction).map((c) => c.id) }));
}
