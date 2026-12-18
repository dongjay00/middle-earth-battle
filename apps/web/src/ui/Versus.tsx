import { useMemo, useState } from 'react';
import { DECKS, type DeckDef } from '@meb/core/engine/decks';
import { CARDS, hero, card } from '@meb/core/engine/ops';
import type { CardDef, PlayerId } from '@meb/core/engine/types';
import type { Difficulty } from '@meb/core/ai/ai';
import { CardView, FACTION_NAME } from './CardView';
import { Emblem } from './Icons';
import { heroArt, isMono } from './art';
import { sfx } from './sound';
import { ScreenHeader } from './Screens';
import { DECK_SIZE, maxCopies, poolFor, deckProblems } from '@meb/core/engine/deckrules';

// ─── custom decks (localStorage) ─────────────────────────────
export interface CustomDeck { id: string; name: string; faction: DeckDef['faction']; hero: string; cards: string[]; }
const KEY = 'meb.decks.v1';
export { DECK_SIZE, maxCopies, poolFor, deckProblems };
export function loadDecks(): CustomDeck[] {
  try { return JSON.parse(localStorage.getItem(KEY) || '[]'); } catch { return []; }
}
function saveDecks(d: CustomDeck[]) { localStorage.setItem(KEY, JSON.stringify(d)); }
export interface VersusChoice {
  me: { hero: string; cards: string[] };
  foe: { hero: string; cards: string[] };
  difficulty: Difficulty;
  first: PlayerId | 'random';
  hp: number;
}

// ═══════════════════════════════════════════════════════════
//  VERSUS SETUP
// ═══════════════════════════════════════════════════════════
export function VersusSetup({ onBack, onStart, onDecks }: { onBack: () => void; onStart: (c: VersusChoice) => void; onDecks: () => void }) {
  const custom = loadDecks().filter((d) => deckProblems(d).length === 0);
  const [mine, setMine] = useState<DeckDef>(DECKS[0]);
  const [myHero, setMyHero] = useState(DECKS[0].heroes[0]);
  const [myList, setMyList] = useState<string>('default');
  const [foe, setFoe] = useState<DeckDef | 'random'>('random');
  const [foeHero, setFoeHero] = useState<string | 'random'>('random');
  const [diff, setDiff] = useState<Difficulty>('normal');
  const [first, setFirst] = useState<PlayerId | 'random'>('random');
  const [hp, setHp] = useState(30);
  const [peek, setPeek] = useState<{ name: string; cards: string[]; hero: string } | null>(null);

  const myCustom = custom.filter((d) => d.faction === mine.faction);
  const pickFaction = (d: DeckDef) => { sfx.click(); setMine(d); setMyHero(d.heroes[0]); setMyList('default'); };
  const chosenCards = myList === 'default' ? mine.cards : custom.find((d) => d.id === myList)?.cards ?? mine.cards;

  const start = () => {
    sfx.horn();
    const fd = foe === 'random' ? DECKS[Math.floor(Math.random() * DECKS.length)] : foe;
    const fh = foeHero === 'random' || foe === 'random' ? fd.heroes[Math.floor(Math.random() * fd.heroes.length)] : foeHero;
    onStart({ me: { hero: myHero, cards: chosenCards }, foe: { hero: fh, cards: fd.cards }, difficulty: diff, first, hp });
  };

  return (
    <div className="versus screen parchment-screen">
      <ScreenHeader title="1인 대전" sub="진영과 영웅을 고르고 컴퓨터와 겨루세요" onBack={onBack} />
      <div className="vs-section-title vs-mine-title">나의 진영</div>
      <div className="deck-row six">
        {DECKS.map((d) => (
          <div key={d.id} className={`deck-banner f-${d.faction} ${mine.id === d.id ? 'sel' : ''}`} onClick={() => pickFaction(d)} onPointerEnter={() => sfx.hover()}>
            <div className="db-art"><img src={heroArt(mine.id === d.id ? myHero : d.heroes[0])} alt="" className={isMono(hero(mine.id === d.id ? myHero : d.heroes[0]).art) ? 'mono' : ''} /></div>
            <div className="db-emblem"><Emblem faction={d.faction} size={44} /></div>
            <div className="db-name">{d.name}</div>
            <div className="db-hero">{FACTION_NAME[d.faction]}</div>
            <div className="db-style">{d.style}</div>
            <div className="db-blurb">{d.blurb}</div>
          </div>
        ))}
      </div>

      <div className="vs-panel">
        <div className="vs-col">
          <div className="vs-section-title">영웅</div>
          <div className="hero-pick">
            {mine.heroes.map((h) => {
              const H = hero(h);
              return (
                <button key={h} className={`hp-card ${myHero === h ? 'on' : ''}`} onClick={() => { sfx.click(); setMyHero(h); }}>
                  <img src={heroArt(h)} alt="" className={isMono(H.art) ? 'mono' : ''} />
                  <div><b>{H.name}</b><small>{H.power.name} ({H.power.cost}) · {H.power.text}</small></div>
                </button>
              );
            })}
          </div>
          <div className="vs-section-title">덱</div>
          <div className="seg wrap">
            <button className={myList === 'default' ? 'on' : ''} onClick={() => setMyList('default')}>기본 덱</button>
            {myCustom.map((d) => <button key={d.id} className={myList === d.id ? 'on' : ''} onClick={() => setMyList(d.id)}>{d.name}</button>)}
            <button className="ghost" onClick={() => { sfx.click(); onDecks(); }}>＋ 덱 편집기</button>
          </div>
          <button className="btn-small peek" onClick={() => setPeek({ name: myList === 'default' ? mine.name : custom.find((d) => d.id === myList)!.name, cards: chosenCards, hero: myHero })}>덱 보기</button>
        </div>

        <div className="vs-col">
          <div className="vs-section-title">상대</div>
          <div className="seg foe-grid">
            <button className={foe === 'random' ? 'on' : ''} onClick={() => { setFoe('random'); setFoeHero('random'); }}>무작위</button>
            {DECKS.map((d) => <button key={d.id} className={foe !== 'random' && foe.id === d.id ? 'on' : ''} onClick={() => { setFoe(d); setFoeHero('random'); }}>{FACTION_NAME[d.faction]}</button>)}
          </div>
          {foe !== 'random' && (
            <div className="seg wrap">
              <button className={foeHero === 'random' ? 'on' : ''} onClick={() => setFoeHero('random')}>영웅 무작위</button>
              {foe.heroes.map((h) => <button key={h} className={foeHero === h ? 'on' : ''} onClick={() => setFoeHero(h)}>{hero(h).name}</button>)}
            </div>
          )}
          <div className="vs-section-title">난이도</div>
          <div className="seg">
            {(['easy', 'normal', 'hard'] as Difficulty[]).map((d) => (
              <button key={d} className={diff === d ? 'on' : ''} onClick={() => setDiff(d)}>{d === 'easy' ? '쉬움' : d === 'normal' ? '보통' : '어려움'}</button>
            ))}
          </div>
        </div>

        <div className="vs-col">
          <div className="vs-section-title">선공</div>
          <div className="seg">
            {([['random', '무작위'], [0, '내가 먼저'], [1, '상대가 먼저']] as const).map(([v, l]) => (
              <button key={String(v)} className={first === v ? 'on' : ''} onClick={() => setFirst(v)}>{l}</button>
            ))}
          </div>
          <div className="vs-section-title">시작 체력</div>
          <div className="seg">
            {[20, 30, 40].map((v) => <button key={v} className={hp === v ? 'on' : ''} onClick={() => setHp(v)}>{v}</button>)}
          </div>
          <button className="btn-primary big vs-start" onClick={start}>전투 시작</button>
        </div>
      </div>
      {peek && <DeckPeek name={peek.name} cards={peek.cards} heroId={peek.hero} onClose={() => setPeek(null)} />}
    </div>
  );
}

function DeckPeek({ name, cards, heroId, onClose }: { name: string; cards: string[]; heroId: string; onClose: () => void }) {
  const counts = useMemo(() => {
    const m = new Map<string, number>();
    cards.forEach((c) => m.set(c, (m.get(c) ?? 0) + 1));
    return [...m.entries()].sort((a, b) => card(a[0]).cost - card(b[0]).cost);
  }, [cards]);
  return (
    <div className="modal" onClick={onClose}>
      <div className="modal-box deck-peek" onClick={(e) => e.stopPropagation()}>
        <div className="dp-title">{name} <small>{hero(heroId).name} · {cards.length}장</small></div>
        <div className="dp-grid">
          {counts.map(([id, n]) => <div key={id} className="dp-card"><CardView cardId={id} />{n > 1 && <span className="dp-n">×{n}</span>}</div>)}
        </div>
        <button className="btn-primary" onClick={onClose}>닫기</button>
      </div>
    </div>
  );
}

// ═══════════════════════════════════════════════════════════
//  DECK BUILDER
// ═══════════════════════════════════════════════════════════
export function DeckBuilder({ onBack }: { onBack: () => void }) {
  const [decks, setDecks] = useState<CustomDeck[]>(loadDecks());
  const blank = (f: DeckDef = DECKS[0]): CustomDeck => ({ id: 'd' + Date.now(), name: `나의 ${FACTION_NAME[f.faction]} 덱`, faction: f.faction, hero: f.heroes[0], cards: [] });
  const [cur, setCur] = useState<CustomDeck>(decks[0] ?? blank());
  const [costF, setCostF] = useState<number | 'all'>('all');
  const [own, setOwn] = useState<'all' | 'faction' | 'neutral'>('all');
  const [big, setBig] = useState<string | null>(null);
  const [msg, setMsg] = useState<string | null>(null);
  const fdeck = DECKS.find((d) => d.faction === cur.faction)!;

  const pool = poolFor(cur.faction).filter((c) =>
    (costF === 'all' || (costF === 7 ? c.cost >= 7 : c.cost === costF)) &&
    (own === 'all' || (own === 'neutral' ? c.faction === 'neutral' : c.faction !== 'neutral')));
  const count = (id: string) => cur.cards.filter((c) => c === id).length;
  const add = (c: CardDef) => {
    if (cur.cards.length >= DECK_SIZE) { flash('덱이 가득 찼습니다'); return; }
    if (count(c.id) >= maxCopies(c)) { flash(c.rarity === 'legendary' ? '전설 카드는 1장까지' : '같은 카드는 2장까지'); return; }
    sfx.draw();
    setCur({ ...cur, cards: [...cur.cards, c.id] });
  };
  const remove = (id: string) => {
    const i = cur.cards.lastIndexOf(id);
    if (i < 0) return;
    sfx.page();
    setCur({ ...cur, cards: cur.cards.filter((_, k) => k !== i) });
  };
  const flash = (t: string) => { setMsg(t); setTimeout(() => setMsg(null), 1600); };
  const save = () => {
    const next = decks.some((d) => d.id === cur.id) ? decks.map((d) => (d.id === cur.id ? cur : d)) : [...decks, cur];
    setDecks(next); saveDecks(next); sfx.horn();
    flash(deckProblems(cur).length ? '저장했습니다 (완성되지 않은 덱은 대전에 쓸 수 없습니다)' : '저장했습니다');
  };
  const del = () => {
    const next = decks.filter((d) => d.id !== cur.id);
    setDecks(next); saveDecks(next); setCur(next[0] ?? blank()); flash('삭제했습니다');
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

  return (
    <div className="deckbuilder screen parchment-screen">
      <ScreenHeader title="덱 편집기" sub="같은 카드는 2장, 전설은 1장까지 · 30장" onBack={onBack} />
      <div className="dbx-left">
        <div className="dbx-filters">
          <div className="seg">
            {([['all', '전체'], ['faction', FACTION_NAME[cur.faction]], ['neutral', '중립']] as const).map(([v, l]) => (
              <button key={v} className={own === v ? 'on' : ''} onClick={() => setOwn(v)}>{l}</button>
            ))}
          </div>
          <div className="seg">
            <button className={costF === 'all' ? 'on' : ''} onClick={() => setCostF('all')}>비용</button>
            {[0, 1, 2, 3, 4, 5, 6, 7].map((c) => <button key={c} className={costF === c ? 'on' : ''} onClick={() => setCostF(c)}>{c === 7 ? '7+' : c}</button>)}
          </div>
        </div>
        <div className="dbx-grid">
          {pool.map((c) => {
            const n = count(c.id); const full = n >= maxCopies(c);
            return (
              <div key={c.id} className={`dbx-card ${full ? 'full' : ''}`} onClick={() => add(c)} onContextMenu={(e) => { e.preventDefault(); setBig(c.id); }}>
                <CardView cardId={c.id} dim={full} />
                {n > 0 && <span className="dbx-n">{n}/{maxCopies(c)}</span>}
              </div>
            );
          })}
        </div>
        <div className="dbx-hint">클릭: 덱에 추가 · 오른쪽 클릭: 크게 보기</div>
      </div>

      <div className="dbx-right">
        <div className="dbx-decks seg wrap">
          {decks.map((d) => <button key={d.id} className={cur.id === d.id ? 'on' : ''} onClick={() => setCur(d)}>{d.name}</button>)}
          <button className="ghost" onClick={() => setCur(blank(fdeck))}>＋ 새 덱</button>
        </div>
        <input className="dbx-name" value={cur.name} maxLength={16} onChange={(e) => setCur({ ...cur, name: e.target.value })} />
        <div className="seg wrap">
          {DECKS.map((d) => <button key={d.id} className={cur.faction === d.faction ? 'on' : ''} onClick={() => setFaction(d.faction)}>{FACTION_NAME[d.faction]}</button>)}
        </div>
        <div className="seg wrap">
          {fdeck.heroes.map((h) => <button key={h} className={cur.hero === h ? 'on' : ''} onClick={() => setCur({ ...cur, hero: h })}>{hero(h).name}</button>)}
        </div>
        <div className="dbx-curve">
          {curve.map((n, i) => (
            <div key={i} className="bar"><span style={{ height: `${Math.min(100, n * 12)}%` }} /><small>{i === 7 ? '7+' : i}</small></div>
          ))}
          <div className={`dbx-count ${cur.cards.length === DECK_SIZE ? 'ok' : ''}`}>{cur.cards.length}<small>/{DECK_SIZE}</small></div>
        </div>
        <div className="dbx-list">
          {listed.map(([id, n]) => {
            const c = card(id);
            return (
              <div key={id} className={`dbx-row r-${c.rarity}`} onClick={() => remove(id)} title="클릭해서 빼기">
                <span className="cost">{c.cost}</span><span className="nm">{c.name}</span><span className="n">{n > 1 ? `×${n}` : ''}</span>
              </div>
            );
          })}
          {!listed.length && <div className="dbx-empty">왼쪽에서 카드를 골라 덱을 채우세요</div>}
        </div>
        <div className="dbx-actions">
          <button className="btn-ghost dark" onClick={() => setCur({ ...cur, cards: [...fdeck.cards] })}>기본 덱 불러오기</button>
          <button className="btn-ghost dark" onClick={del}>삭제</button>
          <button className="btn-primary" onClick={save}>저장</button>
        </div>
        {problems.length > 0 && cur.cards.length > 0 && <div className="dbx-problems">{problems[0]}</div>}
      </div>
      {msg && <div className="toast">{msg}</div>}
      {big && <div className="modal" onClick={() => setBig(null)}><div className="coll-big"><CardView cardId={big} big /></div></div>}
    </div>
  );
}
