import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import gsap from 'gsap';
import type { Action, GameState, PlayerId, Ref, StampedEvent, Unit, Keyword, Faction } from '@meb/core/engine/types';
import {
  applyAction, canPlay, canAttack, attackTargets, validTargets, canUsePower, costOf, needsTarget, sameRef, createGame, STORY_RULES,
} from '@meb/core/engine/engine';
import type { Setup } from '@meb/core/engine/engine';
import { card, hero, hasKw, findUnit, CORRUPTION_MAX } from '@meb/core/engine/ops';
import { chooseAction, type Difficulty } from '@meb/core/ai/ai';
import {
  TUTORIAL_STEPS, tutorialAllows, tutorialStepDone, tutorialCan, tutorialFoeAction, type Focus, type TutorialStep,
} from '@meb/core/tutorial/tutorial';
import { CardView, CardBack, KW_NAME, KW_DESC, RulesText } from './CardView';
import { HopeGem, Emblem } from './Icons';
import { cardArt, heroArt, cardArtKey, isMono, preload } from './art';
import { TokenFrame, TOKEN, HeroFrame, PowerFrame, LocationFrame } from './CardFrame';
import { particles, type FxStyle } from './particles';
import { sfx } from './sound';
import { useStage } from './Stage';

export interface BattleProps {
  setup: Setup;
  difficulty: Difficulty;
  title?: string;
  goal?: string;
  /** Guided first battle: the coach walks through TUTORIAL_STEPS and only lets their actions through. */
  tutorial?: boolean;
  /** Line under 승리 on the result card. */
  winText?: string;
  onEnd: (result: 'win' | 'lose' | 'quit' | 'retry') => void;
}

type Mode =
  | { k: 'idle' }
  | { k: 'drag'; uid: number; sx: number; sy: number; moved: boolean; blocked?: string }
  | { k: 'held'; uid: number }
  | { k: 'target'; src: 'card' | 'unit' | 'power'; uid?: number; pos?: number; from: { x: number; y: number }; sx: number; sy: number; armed: boolean };

const refKey = (r: Ref) => (r.kind === 'hero' ? `h${r.player}` : `u${r.uid}`);
const el = (key: string) => document.querySelector(`[data-ref="${key}"]`) as HTMLElement | null;
const center = (e: Element | null) => {
  if (!e) return { x: innerWidth / 2, y: innerHeight / 2 };
  const r = e.getBoundingClientRect();
  return { x: r.left + r.width / 2, y: r.top + r.height / 2 };
};
const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));
const frame = () => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));

export default function Battle({ setup, difficulty, title, goal, tutorial, winText, onEnd }: BattleProps) {
  const stage = useStage();
  const init = useMemo(() => createGame({ ...setup, seed: setup.seed ?? Math.floor(Math.random() * 1e9) }), []); // eslint-disable-line
  const real = useRef<GameState>(init.state);
  const [view, setView] = useState<GameState>(init.events[0]?.after ?? init.state);
  const queue = useRef<StampedEvent[]>([...init.events]);
  const playing = useRef(false);
  const [busy, setBusy] = useState(true);
  const [mode, setMode] = useState<Mode>({ k: 'idle' });
  const [ptr, setPtr] = useState({ x: 0, y: 0 });
  const [banner, setBanner] = useState<{ text: string; sub?: string; kind: string } | null>(null);
  const [showcase, setShowcase] = useState<{ cardId: string; side: PlayerId } | null>(null);
  const [preview, setPreview] = useState<{ cardId?: string; unit?: Unit; heroP?: PlayerId; locP?: PlayerId; hand?: boolean } | null>(null);
  const [over, setOver] = useState<null | 'win' | 'lose' | 'draw'>(null);
  const [toast, setToast] = useState<string | null>(null);
  const [askQuit, setAskQuit] = useState(false);
  const [deal, setDeal] = useState<{ uid: number; cardId: string }[] | null>(null);
  const [hideHand, setHideHand] = useState<Set<number>>(new Set());
  const [cast, setCast] = useState<string | null>(null);
  const [history, setHistory] = useState<{ key: number; cardId: string; player: PlayerId }[]>([]);
  const [insertAt, setInsertAt] = useState<number | null>(null);
  const [hoverTarget, setHoverTarget] = useState<string | null>(null);
  const fxLayer = useRef<HTMLDivElement>(null);
  const shakeRef = useRef<HTMLDivElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const boardRef = useRef<HTMLDivElement>(null);
  const handRef = useRef<HTMLDivElement>(null);
  const alive = useRef(true);
  // ── tutorial ──
  const [stepIdx, setStepIdx] = useState(0);
  const stepRef = useRef(0);
  const nextStep = () => { stepRef.current = Math.min(stepRef.current + 1, TUTORIAL_STEPS.length - 1); setStepIdx(stepRef.current); };

  const me: PlayerId = 0;
  const foe: PlayerId = 1;
  const rules = setup.storyId ? STORY_RULES[setup.storyId] : undefined;

  // ── setup / teardown ──────────────────────────────────────
  useEffect(() => {
    alive.current = true;
    if (canvasRef.current) particles.attach(canvasRef.current);
    const keys = new Set<string>();
    [...setup.decks[0], ...setup.decks[1]].forEach((id) => keys.add(cardArtKey(id)));
    setup.heroes.forEach((h) => keys.add(hero(h).art));
    preload([...keys]).then(() => { if (alive.current) pump(); });
    const onKey = (e: KeyboardEvent) => { if (e.key === 'Escape') cancel(); if (e.key === ' ' && !e.repeat) { e.preventDefault(); endTurnRef.current(); } };
    addEventListener('keydown', onKey);
    return () => { alive.current = false; particles.detach(); removeEventListener('keydown', onKey); };
  }, []); // eslint-disable-line

  // ── fx helpers ────────────────────────────────────────────
  const floatText = (key: string, text: string, cls: string) => {
    const t = el(key); const layer = fxLayer.current;
    if (!t || !layer) return;
    const c = center(t); const p = stage.toStage(c.x, c.y);
    const d = document.createElement('div');
    d.className = `float-num ${cls}`;
    d.textContent = text;
    d.style.left = p.x + 'px'; d.style.top = p.y + 'px';
    layer.appendChild(d);
    gsap.fromTo(d, { scale: 0.2, opacity: 0, y: 0 }, { scale: 1.25, opacity: 1, duration: 0.18, ease: 'back.out(3)' });
    gsap.to(d, { y: -50, opacity: 0, duration: 0.7, delay: 0.55, ease: 'power1.in', onComplete: () => d.remove() });
  };
  const shake = (power = 6) => {
    if (!shakeRef.current) return;
    gsap.fromTo(shakeRef.current, { x: power, y: -power * 0.6 }, { x: 0, y: 0, duration: 0.45, ease: 'elastic.out(1.2,0.25)' });
  };
  const pulse = (key: string, cls = 'pulse') => {
    const t = el(key); if (!t) return;
    t.classList.remove(cls); void t.offsetWidth; t.classList.add(cls);
    setTimeout(() => t.classList.remove(cls), 700);
  };
  const emitAt = (key: string, style: FxStyle, n = 26, opts = {}) => { const c = center(el(key)); particles.emit(c.x, c.y, style, n, opts); };

  // ── dealing ────────────────────────────────────────────────
  /** Fly a hand card in from its owner's deck. Animates the card *inside* its slot so the fan layout is kept. */
  const flyFromDeck = (uid: number, owner: PlayerId, delay: number) => {
    const slot = el(`c${uid}`); const deck = el(`deck${owner}`);
    const inner = slot?.querySelector(owner === me ? '.card' : '.eh-inner') as HTMLElement | null;
    if (!slot || !deck || !inner) return;
    const a = center(deck), b = center(slot);
    const sc = stage.scale;
    let dx = (a.x - b.x) / sc, dy = (a.y - b.y) / sc;
    // undo the slot's own fan rotation so the card really starts on the deck
    const r = (parseFloat(slot.style.getPropertyValue('--r')) || 0) * Math.PI / 180;
    if (r) { const c = Math.cos(-r), s2 = Math.sin(-r); [dx, dy] = [dx * c - dy * s2, dx * s2 + dy * c]; }
    gsap.fromTo(inner, { x: dx, y: dy, rotation: owner === me ? -18 : 18, scale: 0.5, opacity: 0.4 },
      { x: 0, y: 0, rotation: 0, scale: 1, opacity: 1, duration: 0.5, delay, ease: 'power3.out', clearProps: 'transform,opacity' });
  };

  /** Opening: coin toss → deal to the table face-down → flip → slide into the hand. */
  const runOpening = async (start: StampedEvent, first: PlayerId) => {
    const opening: StampedEvent[] = [];
    while (queue.current.length && queue.current[0].ev.t !== 'turn') opening.push(queue.current.shift()!);
    const final = opening.length ? opening[opening.length - 1].after : start.after;
    setView(start.after);
    await wait(250);
    setBanner({
      text: first === me ? '당신이 먼저 시작합니다' : '상대가 먼저 시작합니다',
      sub: first === me ? '상대는 후공 보상으로 「희망의 불씨」를 받습니다' : '후공 보상으로 「희망의 불씨」를 받습니다',
      kind: 'turn-me',
    });
    sfx.page();
    await wait(1500);
    setBanner(null);
    await wait(200);

    const mine = final.players[me].hand.map((h) => ({ uid: h.uid, cardId: h.cardId }));
    setHideHand(new Set(mine.map((c) => c.uid)));
    setView(final);
    setDeal(mine);
    await frame();

    // opponent's cards slide into their hand while ours are dealt to the table
    final.players[foe].hand.forEach((h, i) => flyFromDeck(h.uid, foe, 0.2 + i * 0.12));

    const deck = center(el(`deck${me}`));
    const cards = [...document.querySelectorAll('[data-deal]')] as HTMLElement[];
    cards.forEach((c, i) => {
      const p = center(c);
      const flip = c.querySelector('.flip') as HTMLElement;
      gsap.set(flip, { rotationY: 180 });
      gsap.fromTo(c, { x: (deck.x - p.x) / stage.scale, y: (deck.y - p.y) / stage.scale, rotation: -14, scale: 0.5, opacity: 0 },
        { x: 0, y: 0, rotation: 0, scale: 1, opacity: 1, duration: 0.55, delay: i * 0.16, ease: 'power3.out', onStart: () => sfx.draw() });
    });
    await wait(cards.length * 160 + 600);
    cards.forEach((c, i) => {
      gsap.to(c.querySelector('.flip'), { rotationY: 0, duration: 0.5, delay: i * 0.12, ease: 'power2.inOut', onStart: () => sfx.page() });
    });
    await wait(cards.length * 120 + 650);
    await wait(1200);

    // slide each card into its (still hidden) hand slot
    cards.forEach((c, i) => {
      const uid = Number(c.dataset.deal);
      const slot = el(`c${uid}`);
      if (!slot) return;
      const a = center(c), b = center(slot);
      const r = parseFloat(slot.style.getPropertyValue('--r')) || 0;
      gsap.to(c, { x: `+=${(b.x - a.x) / stage.scale}`, y: `+=${(b.y - a.y) / stage.scale}`, rotation: r, duration: 0.5, delay: i * 0.06, ease: 'power2.inOut' });
    });
    await wait(500 + cards.length * 60);
    setHideHand(new Set());
    setDeal(null);
    await wait(150);
  };

  // ── event playback ────────────────────────────────────────
  const playEvent = useCallback(async (se: StampedEvent) => {
    const ev = se.ev;
    const commit = () => setView(se.after);
    switch (ev.t) {
      case 'turn': {
        commit();
        const mine = ev.player === me;
        setBanner({ text: mine ? '당신의 차례' : '상대의 차례', kind: mine ? 'turn-me' : 'turn-foe' });
        if (mine) sfx.horn(); else sfx.page();
        await wait(mine ? 1050 : 700);
        setBanner(null);
        await wait(120);
        break;
      }
      case 'banner': {
        commit();
        setBanner({ text: ev.text, sub: ev.sub, kind: 'story' });
        sfx.page();
        await wait(1700);
        setBanner(null);
        await wait(150);
        break;
      }
      case 'start': {
        await runOpening(se, ev.first);
        break;
      }
      case 'draw': {
        commit();
        await frame();
        const isMe = ev.player === me;
        sfx.draw();
        if (ev.burned) {
          floatText(`h${ev.player}`, '손패가 가득 차 카드가 불탔습니다', 'info');
          await wait(500);
          break;
        }
        flyFromDeck(ev.uid, ev.player, 0);
        await wait(isMe ? 300 : 160);
        break;
      }
      case 'play': {
        const c = card(ev.cardId);
        setHistory((h) => [...h, { key: ev.uid, cardId: ev.cardId, player: ev.player }].slice(-8));
        if (ev.player === foe) {
          setShowcase({ cardId: ev.cardId, side: foe });
          sfx.page();
          await wait(1150);
          setShowcase(null);
        } else if (c.type !== 'unit') {
          // my spell / location: the card rises to the centre, flares and dissolves
          setCast(ev.cardId);
          sfx.spell();
          await wait(620);
          const cc = center(document.querySelector('.cast-card'));
          particles.emit(cc.x, cc.y, c.type === 'location' ? 'gold' : 'light', 70, { speed: 7, spread: 60 });
          await wait(260);
          setCast(null);
        }
        commit();
        if (c.type === 'spell') { if (ev.player === foe) sfx.spell(); await wait(120); }
        else if (c.type === 'location') { emitAt(`loc${ev.player}`, 'gold', 40); await wait(300); }
        else sfx.play();
        break;
      }
      case 'summon': {
        commit();
        await frame();
        const t = el(`u${ev.uid}`);
        if (t) {
          gsap.fromTo(t, { scale: 1.5, y: -50, opacity: 0 }, { scale: 1, y: 0, opacity: 1, duration: 0.3, ease: 'power3.in', clearProps: 'transform,opacity' });
          await wait(290);
          sfx.summon();
          emitAt(`u${ev.uid}`, 'dust', 34, { speed: 5, size: 3.5 });
          shake(3);
        }
        await wait(220);
        break;
      }
      case 'attack': {
        const a = el(refKey(ev.src)); const b = el(refKey(ev.dst));
        if (a && b) {
          const ca = center(a), cb = center(b);
          const s = stage.scale;
          const dx = (cb.x - ca.x) / s, dy = (cb.y - ca.y) / s;
          a.style.zIndex = '50';
          sfx.whoosh();
          await new Promise<void>((res) => {
            gsap.timeline({ onComplete: () => { a.style.zIndex = ''; } })
              .to(a, { x: dx * 0.12, y: dy * 0.12 - 18, scale: 1.12, duration: 0.16, ease: 'power1.out' })
              .to(a, { x: dx * 0.82, y: dy * 0.82, duration: 0.14, ease: 'power3.in', onComplete: () => {
                sfx.hit(); particles.emit(cb.x, cb.y, 'dust', 30, { speed: 6 }); particles.emit(cb.x, cb.y, 'blood', 10, { speed: 4 }); shake(5); res(); } })
              .to(a, { x: 0, y: 0, scale: 1, duration: 0.3, ease: 'power2.out', clearProps: 'transform' });
          });
        }
        break;
      }
      case 'projectile': {
        const to = el(refKey(ev.to));
        const from = ev.from ? el(refKey(ev.from)) : null;
        if (to) {
          const style: FxStyle = ev.style === 'arrow' ? 'arrow' : ev.style;
          if (ev.style === 'arrow') sfx.arrow(); else if (ev.style === 'fire') sfx.fire(); else if (ev.style === 'shadow') sfx.shadow(); else sfx.spell();
          await particles.missile(center(from ?? el(`h${se.after.active}`)), center(to), style, ev.style === 'arrow' ? 260 : 380);
        }
        break;
      }
      case 'aoe': {
        commit();
        const layer = fxLayer.current;
        if (layer) {
          const d = document.createElement('div');
          d.className = `aoe-flash aoe-${ev.style} ${ev.player === me ? 'from-me' : 'from-foe'}`;
          layer.appendChild(d);
          gsap.fromTo(d, { opacity: 0 }, { opacity: 1, duration: 0.15, yoyo: true, repeat: 1, onComplete: () => d.remove() });
        }
        const style: FxStyle = ev.style === 'flood' ? 'flood' : ev.style === 'quake' ? 'quake' : ev.style;
        const targetRow = el(ev.player === me ? 'row1' : 'row0');
        if (targetRow) {
          const r = targetRow.getBoundingClientRect();
          for (let i = 0; i < 8; i++) particles.emit(r.left + (r.width * (i + 0.5)) / 8, r.top + r.height / 2, style, 22, { speed: 6, spread: 40 });
        }
        if (ev.style === 'fire') sfx.fire(); else if (ev.style === 'shadow') sfx.shadow(); else if (ev.style === 'quake') sfx.bigHit(); else sfx.spell();
        shake(ev.style === 'quake' || ev.style === 'fire' ? 10 : 5);
        await wait(380);
        break;
      }
      case 'damage': {
        commit();
        const key = refKey(ev.target);
        if (ev.blocked) { sfx.block(); floatText(key, '가호!', 'block'); emitAt(key, 'gold', 30); pulse(key, 'ward-pop'); }
        else {
          floatText(key, `-${ev.amount}`, ev.target.kind === 'hero' ? 'dmg hero' : 'dmg');
          pulse(key, 'hurt');
          if (ev.amount >= 5) { sfx.bigHit(); shake(9); } else if (ev.target.kind === 'hero') { sfx.hit(); shake(4); }
        }
        await wait(140);
        break;
      }
      case 'heal': {
        commit();
        const key = refKey(ev.target);
        sfx.heal(); floatText(key, `+${ev.amount}`, 'heal'); emitAt(key, 'heal', 26, { up: 1 });
        await wait(220);
        break;
      }
      case 'armor': {
        commit(); sfx.block(); floatText(`h${ev.player}`, `방어도 +${ev.amount}`, 'armor'); pulse(`h${ev.player}`, 'pulse');
        await wait(260);
        break;
      }
      case 'buff': {
        commit(); await frame();
        sfx.buff(); emitAt(`u${ev.uid}`, 'gold', 20, { up: 1.5 }); pulse(`u${ev.uid}`, 'buff-pop');
        await wait(170);
        break;
      }
      case 'keyword': { commit(); await frame(); emitAt(`u${ev.uid}`, 'light', 16); pulse(`u${ev.uid}`, 'buff-pop'); await wait(150); break; }
      case 'stun': { commit(); await frame(); emitAt(`u${ev.uid}`, 'flood', 22); sfx.block(); await wait(200); break; }
      case 'death': {
        const t = el(`u${ev.uid}`);
        if (t) {
          emitAt(`u${ev.uid}`, 'ash', 40, { speed: 2.5, size: 4, life: 70 });
          sfx.death();
          await new Promise<void>((res) => gsap.to(t, { scale: 0.8, opacity: 0, filter: 'grayscale(1) brightness(0.4)', rotate: ev.player === me ? -6 : 6, duration: 0.42, ease: 'power2.in', onComplete: () => res() }));
        }
        commit();
        await wait(60);
        break;
      }
      case 'trigger': { pulse(`u${ev.uid}`, 'trigger'); await wait(240); break; }
      case 'power': {
        commit(); pulse(`pw${ev.player}`, 'pulse'); sfx.spell(); emitAt(`pw${ev.player}`, 'gold', 24);
        await wait(250);
        break;
      }
      case 'corruption': {
        commit();
        if (ev.amount > 0) { sfx.corruption(); pulse(`corr${ev.player}`, 'corr-pulse'); floatText(`h${ev.player}`, `타락 +${ev.amount}`, 'corr'); }
        else if (ev.amount < 0 || ev.total === 0) { floatText(`h${ev.player}`, '타락 정화', 'heal'); }
        await wait(260);
        break;
      }
      case 'corrupted': {
        commit();
        setBanner({ text: ev.player === me ? '반지의 유혹에 굴복했다!' : '적이 타락에 삼켜졌다!', sub: '타락이 가득 차 영웅이 8의 피해를 받습니다', kind: 'corrupt' });
        sfx.shadow(); shake(12); emitAt(`h${ev.player}`, 'shadow', 70, { speed: 7 });
        await wait(1400); setBanner(null);
        break;
      }
      case 'location': { commit(); await frame(); pulse(`loc${ev.player}`, 'pulse'); emitAt(`loc${ev.player}`, 'gold', 16); await wait(260); break; }
      case 'locationEnd': { const t = el(`loc${ev.player}`); if (t) { emitAt(`loc${ev.player}`, 'ash', 24); } commit(); await wait(200); break; }
      case 'discard': {
        commit(); setShowcase({ cardId: ev.cardId, side: ev.player }); sfx.fire();
        await wait(900); setShowcase(null); floatText(`h${ev.player}`, '카드를 잃었다', 'info');
        break;
      }
      case 'bounce': case 'steal': { commit(); await frame(); sfx.whoosh(); await wait(260); break; }
      case 'fatigue': { commit(); floatText(`h${ev.player}`, `탈진 ${ev.amount}`, 'info'); await wait(350); break; }
      case 'gameover': {
        commit();
        const w = ev.winner;
        const res = w === 'draw' ? 'draw' : w === me ? 'win' : 'lose';
        const fallen = w === 'draw' ? [me, foe] : [w === me ? foe : me];
        await wait(300);
        for (const p of fallen) {
          const h = el(`h${p}`);
          if (!h) continue;
          h.classList.add('breaking');
          shake(12);
          sfx.bigHit();
          await wait(650);
          const c = center(h);
          particles.emit(c.x, c.y, 'ash', 120, { speed: 6, size: 5, life: 90, spread: 80 });
          particles.emit(c.x, c.y, p === me ? 'shadow' : 'fire', 60, { speed: 8 });
          sfx.death();
          gsap.to(h, { scale: 0.85, opacity: 0, filter: 'grayscale(1) brightness(.4)', duration: 0.7, ease: 'power2.in' });
        }
        await wait(800);
        if (res === 'win') { sfx.victory(); const c = center(el('h1')); for (let i = 0; i < 4; i++) setTimeout(() => particles.emit(c.x, c.y, 'gold', 80, { speed: 9 }), i * 220); }
        else sfx.defeat();
        setOver(res);
        break;
      }
      default: commit();
    }
  }, []); // eslint-disable-line

  const pump = useCallback(async () => {
    if (playing.current) return;
    playing.current = true; setBusy(true);
    while (queue.current.length && alive.current) {
      const se = queue.current.shift()!;
      try { await playEvent(se); } catch (e) { console.error(e); setView(se.after); }
    }
    playing.current = false;
    if (!alive.current) return;
    setView(real.current);
    setBusy(false);
    maybeAI();
  }, []); // eslint-disable-line

  /** Apply an action. Returns null when the tutorial does not allow it right now. */
  const dispatch = useCallback((a: Action): boolean | null => {
    const step = tutorial && real.current.active === me ? TUTORIAL_STEPS[stepRef.current] : undefined;
    if (step && !tutorialAllows(step, a, real.current)) { flash(step.hint ?? '안내를 따라 해 보세요'); return null; }
    const r = applyAction(real.current, a);
    if (!r.ok) return false;
    real.current = r.state;
    if (step && tutorialStepDone(step, r.state)) nextStep();
    queue.current.push(...r.events);
    pump();
    return true;
  }, []); // eslint-disable-line

  const maybeAI = () => {
    const s = real.current;
    if (s.winner !== null || s.active !== foe) return;
    setTimeout(() => {
      if (!alive.current || playing.current) return;
      const a = tutorial ? tutorialFoeAction(real.current) : chooseAction(real.current, difficulty);
      if (!dispatch(a)) dispatch({ type: 'end' });
    }, 420);
  };

  // ── input ─────────────────────────────────────────────────
  const s = real.current;
  const myTurn = !busy && s.active === me && s.winner === null && !over;
  const step: TutorialStep | undefined = tutorial ? TUTORIAL_STEPS[stepIdx] : undefined;
  /** True when the tutorial step allows no action matching `pred`. */
  const tutBlocks = (pred: (a: Action) => boolean) => !!step && !tutorialCan(step, s, pred);
  const tutHint = () => flash(step?.wait.k === 'tap' ? '안내를 읽고 ‘다음’을 눌러 주세요' : step?.hint ?? '안내를 따라 해 보세요');

  const validFor = (m: Mode): Ref[] => {
    if (m.k !== 'target') return [];
    const ok = (a: Action) => !step || tutorialAllows(step, a, s);
    if (m.src === 'unit') { const u = findUnit(s, m.uid!); return u ? attackTargets(s, u).filter((t) => ok({ type: 'attack', attacker: u.uid, target: t })) : []; }
    if (m.src === 'power') return validTargets(s, me, hero(s.players[me].hero.heroId).power.target).filter((t) => ok({ type: 'power', target: t }));
    const hc = s.players[me].hand.find((h) => h.uid === m.uid);
    return hc ? validTargets(s, me, card(hc.cardId).target).filter((t) => ok({ type: 'play', uid: hc.uid, target: t, pos: m.pos })) : [];
  };
  const targets = useMemo(() => validFor(mode).map(refKey), [mode, view]); // eslint-disable-line

  function cancel() { setMode({ k: 'idle' }); setInsertAt(null); setHoverTarget(null); }

  const refUnderPointer = (x: number, y: number): Ref | null => {
    const hit = document.elementFromPoint(x, y)?.closest('[data-ref]') as HTMLElement | null;
    const k = hit?.dataset.ref;
    if (!k) return null;
    if (k[0] === 'h') return { kind: 'hero', player: Number(k.slice(1)) as PlayerId };
    if (k[0] === 'u') return { kind: 'unit', uid: Number(k.slice(1)) };
    return null;
  };
  const overBoard = (x: number, y: number) => {
    const r = boardRef.current?.getBoundingClientRect();
    return !!r && x > r.left - 40 && x < r.right + 40 && y > r.top - 30 && y < r.bottom + 60;
  };
  const insertIndex = (x: number) => {
    const units = [...document.querySelectorAll('[data-row="0"] .unit')] as HTMLElement[];
    let i = 0;
    for (const u of units) { const c = center(u); if (x > c.x) i++; }
    return i;
  };
  const handTop = () => (handRef.current?.getBoundingClientRect().top ?? innerHeight) - 30;

  const tryPlay = (uid: number, target?: Ref, pos?: number) => {
    const ok = dispatch({ type: 'play', uid, target, pos });
    if (ok === false) flash('그 대상에게는 사용할 수 없습니다');
    cancel();
  };
  const flash = (t: string) => { setToast(t); setTimeout(() => setToast(null), 1400); };
  /** Gentle "no" shake: only the card inside the slot moves, so the fan layout is never disturbed. */
  const shakeCard = (uid: number) => {
    const inner = el(`c${uid}`)?.querySelector('.card') as HTMLElement | null;
    if (!inner) return;
    gsap.killTweensOf(inner);
    gsap.fromTo(inner, { x: -7 }, { x: 0, duration: 0.45, ease: 'elastic.out(1,0.3)', clearProps: 'transform' });
    const gem = inner.querySelector('.gem-cost');
    if (gem) { gem.classList.remove('deny'); void (gem as HTMLElement).getBoundingClientRect(); gem.classList.add('deny'); setTimeout(() => gem.classList.remove('deny'), 700); }
  };
  /** Let a dragged card glide from where it was dropped back into its slot. */
  const returnToHand = (uid: number, x: number, y: number) => {
    requestAnimationFrame(() => {
      const slot = el(`c${uid}`); const inner = slot?.querySelector('.card') as HTMLElement | null;
      if (!slot || !inner) return;
      const b = center(slot);
      let dx = (x - b.x) / stage.scale, dy = (y - b.y) / stage.scale;
      const r = (parseFloat(slot.style.getPropertyValue('--r')) || 0) * Math.PI / 180;
      if (r) { const c = Math.cos(-r), s2 = Math.sin(-r); [dx, dy] = [dx * c - dy * s2, dx * s2 + dy * c]; }
      gsap.killTweensOf(inner);
      gsap.fromTo(inner, { x: dx, y: dy, scale: 1.08 }, { x: 0, y: 0, scale: 1, duration: 0.38, ease: 'power3.out', clearProps: 'transform' });
    });
  };
  /** Cancel a drag: the card flies home instead of snapping. */
  const cancelDrag = (uid: number, x: number, y: number) => { cancel(); returnToHand(uid, x, y); sfx.page(); };

  const onCardDown = (e: React.PointerEvent, uid: number) => {
    if (e.button !== 0) return;
    if (!myTurn) return;
    if (mode.k === 'target') { cancel(); return; }
    if (!canPlay(s, me, uid)) {
      const hc = s.players[me].hand.find((h) => h.uid === uid)!;
      const def = card(hc.cardId);
      const reason = costOf(s, me, uid) > s.players[me].hope ? '희망이 부족합니다'
        : def.type === 'unit' ? '전장이 가득 찼습니다' : '사용할 대상이 없습니다';
      setMode({ k: 'drag', uid, sx: e.clientX, sy: e.clientY, moved: false, blocked: reason });
      setPtr({ x: e.clientX, y: e.clientY });
      return;
    }
    if (tutBlocks((a) => a.type === 'play' && a.uid === uid)) { tutHint(); shakeCard(uid); return; }
    sfx.click();
    setMode({ k: 'drag', uid, sx: e.clientX, sy: e.clientY, moved: false });
    setPtr({ x: e.clientX, y: e.clientY });
  };

  const beginTargeting = (src: 'card' | 'unit' | 'power', from: { x: number; y: number }, e: { clientX: number; clientY: number }, uid?: number, pos?: number) => {
    setMode({ k: 'target', src, uid, pos, from, sx: e.clientX, sy: e.clientY, armed: false });
  };

  const onUnitDown = (e: React.PointerEvent, u: Unit) => {
    if (e.button !== 0 || !myTurn) return;
    if (mode.k === 'target') return; // handled on up
    if (u.owner !== me) return;
    if (!canAttack(s, u)) {
      if (u.sleeping && !hasKw(u, 'charge') && !hasKw(u, 'rush')) flash('이번 턴에 소환되어 아직 공격할 수 없습니다');
      else if (u.stunned) flash('기절 상태입니다');
      else if (u.attacksMade > 0) flash('이미 공격했습니다');
      else if (u.atk <= 0) flash('공격력이 없습니다');
      return;
    }
    if (tutBlocks((a) => a.type === 'attack' && a.attacker === u.uid)) { tutHint(); return; }
    sfx.click();
    beginTargeting('unit', center(el(`u${u.uid}`)), e, u.uid);
    setPtr({ x: e.clientX, y: e.clientY });
  };

  const onPowerClick = (e: React.PointerEvent) => {
    if (!myTurn) return;
    if (!canUsePower(s, me)) { flash(s.players[me].hero.powerUsed ? '이번 턴에 이미 사용했습니다' : '희망이 부족합니다'); return; }
    if (tutBlocks((a) => a.type === 'power')) { tutHint(); return; }
    const pw = hero(s.players[me].hero.heroId).power;
    sfx.click();
    if (pw.target) beginTargeting('power', center(el(`pw${me}`)), e);
    else { dispatch({ type: 'power' }); }
  };

  const onMove = (e: React.PointerEvent) => {
    const x = e.clientX, y = e.clientY;
    if (mode.k === 'drag') {
      const moved = mode.moved || Math.hypot(x - mode.sx, y - mode.sy) > 12;
      if (moved !== mode.moved) setMode({ ...mode, moved });
      const hc = s.players[me].hand.find((h) => h.uid === mode.uid);
      if (hc && moved) {
        const def = card(hc.cardId);
        if (def.type === 'unit' && !mode.blocked) setInsertAt(overBoard(x, y) ? insertIndex(x) : null);
        else if (!mode.blocked && def.type === 'spell' && needsTarget(s, me, def.id) && y < handTop() - 30) {
          beginTargeting('card', center(el(`h${me}`)), { clientX: mode.sx, clientY: mode.sy }, mode.uid);
          setMode((m) => (m.k === 'target' ? { ...m, armed: true } : m));
        }
      }
    }
    if (mode.k === 'target') {
      const r = refUnderPointer(x, y);
      setHoverTarget(r ? refKey(r) : null);
      if (!mode.armed && Math.hypot(x - mode.sx, y - mode.sy) > 14) setMode({ ...mode, armed: true });
    }
    if (mode.k !== 'idle' || ptr.x !== 0) setPtr({ x, y });
  };

  const onUp = (e: React.PointerEvent) => {
    const x = e.clientX, y = e.clientY;
    if (e.button === 2) { cancel(); return; }
    if (mode.k === 'drag') {
      const hc = s.players[me].hand.find((h) => h.uid === mode.uid);
      if (!hc) return cancel();
      const def = card(hc.cardId);
      if (mode.blocked) {
        flash(mode.blocked);
        if (mode.moved) cancelDrag(mode.uid, x, y);
        else { cancel(); }
        shakeCard(mode.uid);
        return;
      }
      if (!mode.moved) { setMode({ k: 'held', uid: mode.uid }); return; }
      if (def.type === 'unit') {
        if (overBoard(x, y)) {
          const pos = insertIndex(x);
          if (needsTarget(s, me, def.id)) { setInsertAt(pos); beginTargeting('card', { x, y }, e, mode.uid, pos); setMode((m) => (m.k === 'target' ? { ...m, armed: true } : m)); return; }
          return tryPlay(mode.uid, undefined, pos);
        }
        return cancelDrag(mode.uid, x, y);
      }
      if (y < handTop()) {
        if (def.type === 'spell' && needsTarget(s, me, def.id)) { beginTargeting('card', center(el(`h${me}`)), e, mode.uid); return; }
        return tryPlay(mode.uid);
      }
      return cancelDrag(mode.uid, x, y);
    }
    if (mode.k === 'held') {
      const hc = s.players[me].hand.find((h) => h.uid === mode.uid);
      if (!hc) return cancel();
      const def = card(hc.cardId);
      const hit = (document.elementFromPoint(x, y)?.closest('[data-hand-uid]') as HTMLElement | null)?.dataset.handUid;
      if (hit) { cancel(); return; }
      if (def.type === 'unit') {
        if (overBoard(x, y)) {
          const pos = insertIndex(x);
          if (needsTarget(s, me, def.id)) { setInsertAt(pos); beginTargeting('card', { x, y }, e, mode.uid, pos); setMode((m) => (m.k === 'target' ? { ...m, armed: true } : m)); return; }
          return tryPlay(mode.uid, undefined, pos);
        }
        return cancel();
      }
      if (y < handTop()) {
        if (def.type === 'spell' && needsTarget(s, me, def.id)) { beginTargeting('card', center(el(`h${me}`)), e, mode.uid); setMode((m) => (m.k === 'target' ? { ...m, armed: true } : m)); return; }
        return tryPlay(mode.uid);
      }
      return cancel();
    }
    if (mode.k === 'target') {
      const r = refUnderPointer(x, y);
      const valid = r && validFor(mode).some((t) => sameRef(t, r));
      if (!valid) {
        if (!mode.armed) return; // simple click on the source: keep aiming
        if (mode.src === 'card' && mode.pos !== undefined) {
          // unit with optional battlecry: play without a target only if there were no choices
          const hc = s.players[me].hand.find((h) => h.uid === mode.uid);
          if (hc && validFor(mode).length === 0) return tryPlay(mode.uid!, undefined, mode.pos);
        }
        if (r) flash(step && step.wait.k === 'act' ? step.hint ?? '안내를 따라 해 보세요' : '올바른 대상이 아닙니다');
        return cancel();
      }
      if (mode.src === 'unit') { dispatch({ type: 'attack', attacker: mode.uid!, target: r! }); cancel(); return; }
      if (mode.src === 'power') { dispatch({ type: 'power', target: r! }); cancel(); return; }
      return tryPlay(mode.uid!, r!, mode.pos);
    }
  };

  const endTurnRef = useRef<() => void>(() => {});
  const endTurn = () => {
    if (!myTurn) return;
    if (tutBlocks((a) => a.type === 'end')) { tutHint(); return; }
    sfx.click();
    cancel();
    dispatch({ type: 'end' });
  };
  endTurnRef.current = endTurn;

  // ── derived view data ─────────────────────────────────────
  const V = view;
  const P = V.players;
  const myState = P[me];
  const anyMove = myTurn && (myState.hand.some((h) => canPlay(s, me, h.uid)) || myState.board.some((u) => canAttack(s, u)) || canUsePower(s, me));
  const draggingUid = mode.k === 'drag' && mode.moved ? mode.uid : mode.k === 'held' ? mode.uid : mode.k === 'target' && mode.src === 'card' ? mode.uid : null;
  const arrowFrom = mode.k === 'target' ? stage.toStage(mode.from.x, mode.from.y) : null;
  const arrowTo = stage.toStage(ptr.x, ptr.y);
  const draggedCard = draggingUid !== null ? myState.hand.find((h) => h.uid === draggingUid) : undefined;
  // 대열: while placing a formation unit, light up the two units it would stand between
  const formation = !!draggedCard && !!card(draggedCard.cardId).positional;
  // ── tutorial coach ──
  // the coach moves on to the next step only once the action's animation has played out
  const [shownIdx, setShownIdx] = useState(0);
  useEffect(() => { if (!busy) setShownIdx(stepIdx); }, [busy, stepIdx]);
  const shown = tutorial ? TUTORIAL_STEPS[shownIdx] : undefined;
  const coachOn = !!shown && !over && !deal && V.turn > 0 && s.winner === null && s.active === me && V.active === me;
  const [spot, setSpot] = useState<{ x: number; y: number; w: number; h: number } | null>(null);
  useEffect(() => {
    // a step whose action became impossible (e.g. the unit it names died) is skipped
    if (step?.wait.k === 'act' && myTurn && !tutorialCan(step, s, () => true)) nextStep();
  }, [stepIdx, myTurn, view]); // eslint-disable-line
  useEffect(() => {
    if (!coachOn || !shown?.focus) { setSpot(null); return; }
    const measure = () => {
      const els = focusEls(shown.focus!, real.current);
      if (!els.length) { setSpot(null); return; }
      let l = Infinity, t = Infinity, r = -Infinity, b = -Infinity;
      for (const e of els) { const rc = e.getBoundingClientRect(); l = Math.min(l, rc.left); t = Math.min(t, rc.top); r = Math.max(r, rc.right); b = Math.max(b, rc.bottom); }
      const a = stage.toStage(l, t), z = stage.toStage(r, b);
      const n = { x: Math.round(a.x), y: Math.round(a.y), w: Math.round(z.x - a.x), h: Math.round(z.y - a.y) };
      setSpot((p) => (p && p.x === n.x && p.y === n.y && p.w === n.w && p.h === n.h ? p : n));
    };
    measure();
    const iv = setInterval(measure, 180);
    return () => clearInterval(iv);
  }, [coachOn, shownIdx, stage.scale]); // eslint-disable-line
  const coachHigh = !!spot && spot.y + spot.h / 2 > 450 && shown?.focus?.k !== 'end';

  const survive = rules?.surviveTurns ? Math.max(0, rules.surviveTurns - V.turnsTaken[0] + (V.active === 0 ? 1 : 0)) : null;

  return (
    <div className="battle" onPointerMove={onMove} onPointerUp={onUp} onContextMenu={(e) => { e.preventDefault(); cancel(); }}>
      <div className="battle-shake" ref={shakeRef}>
        <BattleBackground factions={[hero(V.players[me].hero.heroId).faction, hero(V.players[foe].hero.heroId).faction]} />
        <History items={history} onHover={setPreview} />

        {/* ── top-left: menu & objective ── */}
        <div className="hud-tl">
          <button className="btn-ghost" onClick={() => { sfx.click(); setAskQuit(true); }}>☰ 나가기</button>
          {title && (
            <div className="objective">
              <div className="obj-title">{title}</div>
              {goal && <div className="obj-goal">{goal}</div>}
              {survive !== null && <div className="obj-count">남은 턴 <b>{survive}</b></div>}
            </div>
          )}
        </div>

        {/* ── enemy hand ── */}
        <div className="enemy-hand">
          {P[foe].hand.map((h, i, arr) => (
            <div key={h.uid} data-ref={`c${h.uid}`} className="eh-card" style={{ transform: `translateX(${(i - (arr.length - 1) / 2) * 46}px) rotate(${(i - (arr.length - 1) / 2) * -4}deg)` }}>
              <div className="eh-inner"><CardBack /></div>
            </div>
          ))}
        </div>

        {/* ── heroes ── */}
        <HeroView p={foe} st={V} targetable={targets.includes(`h${foe}`)} aimed={hoverTarget === `h${foe}`} onHover={setPreview} />
        <HeroView p={me} st={V} targetable={targets.includes(`h${me}`)} aimed={hoverTarget === `h${me}`} onHover={setPreview} />
        <PowerButton p={foe} st={V} usable={false} onDown={() => {}} onHover={setPreview} />
        <PowerButton p={me} st={V} usable={myTurn && canUsePower(s, me)} onDown={onPowerClick} onHover={setPreview} />
        <LocationSlot p={foe} st={V} onHover={setPreview} />
        <LocationSlot p={me} st={V} onHover={setPreview} />

        {/* ── decks ── */}
        <DeckPile p={foe} count={P[foe].deck.length} />
        <DeckPile p={me} count={P[me].deck.length} />

        {/* ── hope ── */}
        <HopeBar p={foe} st={V} />
        <HopeBar p={me} st={V} />

        {/* ── board ── */}
        <div className="board" ref={boardRef}>
          {([foe, me] as PlayerId[]).map((p) => (
            <div key={p} className={`row row-${p === me ? 'me' : 'foe'}`} data-row={p} data-ref={`row${p}`}>
              {P[p].board.map((u, i) => (
                <FragmentWithGap key={u.uid} gap={p === me && insertAt === i && draggingUid !== null} formation={formation}>
                  <UnitView
                    u={u}
                    ready={myTurn && p === me && canAttack(s, u) && mode.k !== 'target'}
                    targetable={targets.includes(`u${u.uid}`)}
                    aimed={hoverTarget === `u${u.uid}`}
                    attacking={mode.k === 'target' && mode.src === 'unit' && mode.uid === u.uid}
                    neighbor={p === me && formation && insertAt !== null && (i === insertAt - 1 || i === insertAt)}
                    onDown={(e) => onUnitDown(e, u)}
                    onHover={setPreview}
                  />
                </FragmentWithGap>
              ))}
              {p === me && insertAt !== null && insertAt >= P[p].board.length && draggingUid !== null && <div className={`unit-gap ${formation ? 'formation' : ''}`} />}
            </div>
          ))}
        </div>

        {/* ── end turn ── */}
        <button className={`end-turn ${myTurn ? (anyMove ? 'ready' : 'done') : 'waiting'}`} onClick={endTurn} disabled={!myTurn}>
          <span>{myTurn ? '턴 종료' : busy && V.active === me ? '…' : '상대 턴'}</span>
        </button>

        {/* ── my hand ── */}
        <div className={`my-hand ${mode.k !== 'idle' ? 'busy' : ''}`} ref={handRef}>
          {myState.hand.map((h, i, arr) => {
            const n = arr.length; const mid = (n - 1) / 2; const off = i - mid;
            const spread = Math.min(112, 820 / Math.max(n, 1));
            const playable = myTurn && canPlay(s, me, h.uid);
            const hidden = draggingUid === h.uid && mode.k !== 'held';
            return (
              <div
                key={h.uid}
                data-ref={`c${h.uid}`}
                data-hand-uid={h.uid}
                className={`hand-slot ${hideHand.has(h.uid) ? 'dealt-hidden' : ''} ${playable ? 'playable' : ''} ${hidden ? 'ghosted' : ''} ${mode.k === 'held' && mode.uid === h.uid ? 'held' : ''}`}
                style={{ '--x': `${off * spread}px`, '--r': `${off * 3.2}deg`, '--y': `${Math.abs(off) * Math.abs(off) * 3.2}px`, zIndex: 10 + i } as React.CSSProperties}
                onPointerDown={(e) => onCardDown(e, h.uid)}
                onPointerEnter={() => { sfx.hover(); if (mode.k === 'idle') setPreview({ cardId: h.cardId, hand: true }); }}
                onPointerLeave={(e) => { setPreview(null); const c = (e.currentTarget as HTMLElement).querySelector('.card') as HTMLElement | null; if (c) { c.style.removeProperty('--tx'); c.style.removeProperty('--ty'); } }}
                onPointerMove={(e) => {
                  const c = (e.currentTarget as HTMLElement).querySelector('.card') as HTMLElement | null; if (!c || mode.k !== 'idle') return;
                  const r = c.getBoundingClientRect();
                  c.style.setProperty('--tx', `${(((e.clientX - r.left) / r.width) - 0.5) * 18}deg`);
                  c.style.setProperty('--ty', `${(0.5 - ((e.clientY - r.top) / r.height)) * 14}deg`);
                }}
              >
                <CardView cardId={h.cardId} cost={costOf(V, me, h.uid)} />
              </div>
            );
          })}
        </div>

        {deal && (
          <div className="deal-row">
            {deal.map((c) => (
              <div key={c.uid} className={`deal-card ${c.cardId === 'hope_spark' ? 'bonus' : ''}`} data-deal={c.uid}>
                <div className="flip">
                  <div className="face front"><CardView cardId={c.cardId} /></div>
                  <div className="face back"><CardBack /></div>
                </div>
                {c.cardId === 'hope_spark' && <div className="deal-tag">후공 보상</div>}
              </div>
            ))}
          </div>
        )}

        {/* ── dragged card ghost ── */}
        {mode.k === 'drag' && mode.moved && draggedCard && (
          <div className={`drag-ghost ${mode.blocked ? 'blocked' : ''}`} style={{ left: arrowTo.x, top: arrowTo.y }}>
            {mode.blocked && <div className="ghost-reason">{mode.blocked}</div>}
            <CardView cardId={draggedCard.cardId} cost={costOf(V, me, draggedCard.uid)} />
          </div>
        )}

        {/* ── targeting arrow ── */}
        {arrowFrom && mode.k === 'target' && (
          <TargetArrow from={arrowFrom} to={arrowTo} kind={mode.src === 'unit' ? 'attack' : 'spell'} locked={!!hoverTarget && targets.includes(hoverTarget)} />
        )}
        {mode.k === 'target' && mode.src === 'card' && draggedCard && (
          <div className="aim-card"><CardView cardId={draggedCard.cardId} /></div>
        )}

        <canvas ref={canvasRef} className="fx-canvas" width={1600} height={900} />
        <div className="fx-layer" ref={fxLayer} />

        {/* ── preview ── */}
        {preview && mode.k === 'idle' && !showcase && <Preview pv={preview} st={V} />}
        {showcase && (
          <div className={`showcase side-${showcase.side}`}>
            <CardView cardId={showcase.cardId} big />
          </div>
        )}

        {cast && <div className="cast-card"><CardView cardId={cast} big /></div>}
        {banner && (
          <div className={`banner ${banner.kind}`}>
            <div className="banner-text">{banner.text}</div>
            {banner.sub && <div className="banner-sub">{banner.sub}</div>}
          </div>
        )}
        {coachOn && shown && (
          <>
            {spot
              ? <div className={`coach-spot ${shown.wait.k === 'tap' ? 'dim' : ''}`} style={{ left: spot.x - 12, top: spot.y - 12, width: spot.w + 24, height: spot.h + 24 }} />
              : shown.wait.k === 'tap' && <div className="coach-dim" />}
            <div key={shown.id} className={`coach ${coachHigh ? 'high' : 'low'}`} onPointerUp={(e) => e.stopPropagation()}>
              <div className="coach-head">
                <span className="coach-count">튜토리얼 {shownIdx + 1}/{TUTORIAL_STEPS.length}</span>
                <button className="coach-skip" onClick={() => { sfx.click(); setAskQuit(true); }}>그만두기</button>
              </div>
              <div className="coach-title">{shown.title}</div>
              <CoachText text={shown.text} />
              {shown.wait.k === 'tap'
                ? <button className="btn-primary coach-next" onClick={() => { sfx.page(); nextStep(); }}>다음 ▸</button>
                : <div className="coach-do">{shown.wait.k === 'free' ? '▸ 자유롭게 싸워 보세요' : '▸ 직접 해 보세요'}</div>}
            </div>
          </>
        )}
        {toast && <div className="toast">{toast}</div>}

        {askQuit && (
          <div className="modal" onPointerUp={(e) => e.stopPropagation()}>
            <div className="modal-box notice">
              <p>전투를 포기하고 나가시겠습니까?</p>
              <div style={{ display: 'flex', gap: 12, justifyContent: 'center' }}>
                <button className="btn-ghost dark" onClick={() => setAskQuit(false)}>계속 싸운다</button>
                <button className="btn-primary" onClick={() => onEnd('quit')}>나간다</button>
              </div>
            </div>
          </div>
        )}
        {over && (
          <div className={`gameover ${over}`}>
            <div className="go-card">
              <div className="go-emblem"><Emblem faction={hero(V.players[over === 'lose' ? foe : me].hero.heroId).faction} size={110} /></div>
              <div className="go-title">{over === 'win' ? '승리' : over === 'lose' ? '패배' : '무승부'}</div>
              <div className="go-sub">
                {over === 'win' ? winText ?? (rules?.surviveWinText && V.players[foe].hero.hp > 0 ? rules.surviveWinText : '어둠이 물러갔습니다.') : over === 'lose' ? '그림자가 땅을 덮었습니다…' : '양쪽 모두 쓰러졌습니다.'}
              </div>
              <div className="go-btns">
                {over !== 'win' && <button className="btn-ghost" onClick={() => onEnd('retry')}>다시 도전</button>}
                <button className="btn-primary" onClick={() => onEnd(over === 'win' ? 'win' : 'lose')}>계속</button>
              </div>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}

/** Elements the tutorial coach points at, measured by the spotlight. */
function focusEls(f: Focus, s: GameState): Element[] {
  const q = (sel: string) => [...document.querySelectorAll(sel)];
  switch (f.k) {
    case 'hero': return q(`[data-ref="h${f.p}"] .hero-medal`).length ? q(`[data-ref="h${f.p}"] .hero-medal`) : q(`[data-ref="h${f.p}"]`);
    case 'hope': return q(`[data-ref="hope${f.p}"]`);
    case 'power': return q(`[data-ref="pw${f.p}"]`);
    case 'deck': return q(`[data-ref="deck${f.p}"]`);
    case 'row': { const us = q(`[data-row="${f.p}"] .unit`); return us.length ? us : q(`[data-ref="row${f.p}"]`); }
    case 'unit': { const u = s.players[f.p].board.find((x) => x.cardId === f.cardId); return u ? q(`[data-ref="u${u.uid}"]`) : []; }
    case 'handCard': { const h = s.players[0].hand.find((x) => x.cardId === f.cardId); return h ? q(`[data-ref="c${h.uid}"] .card`) : []; }
    case 'hand': return q('.my-hand .hand-slot .card');
    case 'end': return q('.end-turn');
  }
}

/** Coach paragraphs; «word» is emphasised. */
function CoachText({ text }: { text: string }) {
  return (
    <div className="coach-text">
      {text.split('\n').map((line, i) => (
        <p key={i}>{line.split(/«|»/).map((part, j) => (j % 2 ? <b key={j}>{part}</b> : part))}</p>
      ))}
    </div>
  );
}

function FragmentWithGap({ gap, formation, children }: { gap: boolean; formation?: boolean; children: React.ReactNode }) {
  return <>{gap && <div className={`unit-gap ${formation ? 'formation' : ''}`} />}{children}</>;
}

// ═══════════════════════════════════════════════════════════
function BattleBackground({ factions }: { factions: [Faction, Faction] }) {
  const corner = 'M0 34V8Q0 0 8 0H34L28 6H10Q6 6 6 10V28Z';
  return (
    <div className="battle-bg">
      <div className="table-wood" />
      <div className="table-mat">
        <div className="mat-half foe"><Emblem faction={factions[1]} size={230} /></div>
        <div className="mat-half me"><Emblem faction={factions[0]} size={230} /></div>
        <svg className="mat-ornament" viewBox="0 0 1340 420" preserveAspectRatio="none">
          <g fill="none" stroke="#5a3a14">
            <rect x="14" y="14" width="1312" height="392" rx="16" strokeWidth="1.4" opacity=".55" />
            <rect x="22" y="22" width="1296" height="376" rx="12" strokeWidth=".7" strokeDasharray="2 5" opacity=".45" />
            <path d="M70 210H600M740 210H1270" strokeWidth="1.2" opacity=".5" />
            <path d="M70 205H600M740 215H1270" strokeWidth=".5" opacity=".35" />
          </g>
          <g transform="translate(670 210)" fill="none" stroke="#5a3a14" opacity=".55">
            <circle r="46" strokeWidth="1.2" /><circle r="38" strokeWidth=".6" strokeDasharray="1.5 3.5" />
            <path d="M0 -60L8 -8L60 0L8 8L0 60L-8 8L-60 0L-8 -8Z" fill="#5a3a1422" strokeWidth="1" />
            <path d="M-34 -34L34 34M34 -34L-34 34" strokeWidth=".5" strokeDasharray="2 4" />
          </g>
        </svg>
        {[[0, 0, 1, 1], [1, 0, -1, 1], [0, 1, 1, -1], [1, 1, -1, -1]].map(([x, y, sx, sy], i) => (
          <svg key={i} className="mat-corner" viewBox="0 0 34 34" style={{ [x ? 'right' : 'left']: -6, [y ? 'bottom' : 'top']: -6, transform: `scale(${sx}, ${sy})` } as React.CSSProperties}>
            <path d={corner} fill="url(#mt-legend)" stroke="#1a1008" strokeWidth="1" />
            <circle cx="9" cy="9" r="2.4" fill="#2a1606" />
          </svg>
        ))}
      </div>
    </div>
  );
}

function HeroView({ p, st, targetable, aimed, onHover }: { p: PlayerId; st: GameState; targetable: boolean; aimed: boolean; onHover: (v: any) => void }) {
  const pl = st.players[p];
  const h = hero(pl.hero.heroId);
  const corr = Math.min(pl.corruption, CORRUPTION_MAX) / CORRUPTION_MAX;
  const R = 90, C = 2 * Math.PI * R;
  return (
    <div
      className={`hero-wrap ${p === 0 ? 'me' : 'foe'} ${targetable ? 'targetable' : ''} ${aimed ? 'aimed' : ''} ${st.active === p ? 'active' : ''} ${pl.hero.hp <= 0 ? 'fallen' : ''}`}
      data-ref={`h${p}`}
      onPointerEnter={() => onHover({ heroP: p })}
      onPointerLeave={() => onHover(null)}
    >
      <svg className="corr-ring" viewBox="0 0 200 200" data-ref={`corr${p}`}>
        <circle cx="100" cy="100" r={R} className="corr-track" />
        <circle cx="100" cy="100" r={R} className={`corr-fill ${corr === 0 ? 'zero' : ''}`} strokeDasharray={`${C * corr} ${C}`} transform="rotate(-90 100 100)" />
      </svg>
      <div className="hero-medal">
        <img src={heroArt(pl.hero.heroId)} alt="" draggable={false} className={isMono(h.art) ? 'mono' : ''} />
        <div className="medal-vignette" />
        <svg className="hero-cracks" viewBox="0 0 132 132"><path d="M66 0L60 34L74 52L58 80L70 104L62 132M60 34L30 26M74 52L110 44M58 80L22 92M70 104L104 116" /></svg>
      </div>
      <HeroFrame faction={h.faction} name={h.name} hp={Math.max(0, pl.hero.hp)} maxHp={pl.hero.maxHp} armor={pl.hero.armor} side={p === 0 ? 'me' : 'foe'} />
      {pl.corruption > 0 && <div className="corr-num" title="타락">타락 {pl.corruption}/{CORRUPTION_MAX}</div>}
    </div>
  );
}

function PowerButton({ p, st, usable, onDown, onHover }: { p: PlayerId; st: GameState; usable: boolean; onDown: (e: React.PointerEvent) => void; onHover: (v: any) => void }) {
  const pl = st.players[p];
  const h = hero(pl.hero.heroId);
  return (
    <div
      className={`power ${p === 0 ? 'me' : 'foe'} ${usable ? 'usable' : ''} ${pl.hero.powerUsed ? 'used' : ''}`}
      data-ref={`pw${p}`}
      onPointerDown={(e) => { e.stopPropagation(); onDown(e); }}
      onPointerEnter={() => onHover({ heroP: p })}
      onPointerLeave={() => onHover(null)}
    >
      <div className="power-coin">
        <div className="power-face front"><Emblem faction={h.faction} size={34} /></div>
        <div className="power-face back"><span>사용함</span></div>
      </div>
      <PowerFrame faction={h.faction} cost={h.power.cost} name={h.power.name} />
    </div>
  );
}

function LocationSlot({ p, st, onHover }: { p: PlayerId; st: GameState; onHover: (v: any) => void }) {
  const loc = st.players[p].location;
  const def = loc ? card(loc.cardId) : null;
  return (
    <div className={`loc-slot ${p === 0 ? 'me' : 'foe'} ${loc ? 'has' : ''}`} data-ref={`loc${p}`}
      onPointerEnter={() => loc && onHover({ cardId: loc.cardId, locP: p })} onPointerLeave={() => onHover(null)}>
      {loc && def ? (
        <>
          <div className="loc-art"><img src={cardArt(loc.cardId)} alt="" draggable={false} className={isMono(cardArtKey(loc.cardId)) ? 'mono' : ''} /></div>
          <LocationFrame faction={def.faction} turns={loc.turnsLeft} />
          <div className="loc-name">{def.name}</div>
        </>
      ) : (
        <svg className="loc-empty" viewBox="0 0 96 116">
          <path d="M48 8C71 8 88 29 88 58C88 87 71 108 48 108C25 108 8 87 8 58C8 29 25 8 48 8Z" fill="#00000022" stroke="#c9a24a55" strokeWidth="1.4" strokeDasharray="3 4" />
          <text x="48" y="62" textAnchor="middle">지형</text>
        </svg>
      )}
    </div>
  );
}

function HopeBar({ p, st }: { p: PlayerId; st: GameState }) {
  const pl = st.players[p];
  return (
    <div className={`hope-bar ${p === 0 ? 'me' : 'foe'}`} data-ref={`hope${p}`}>
      <div className="hope-medal"><span>{pl.hope}</span><small>/{pl.maxHope}</small></div>
      <div className="hope-tray">
        {Array.from({ length: 10 }).map((_, i) => (
          <span key={i} className={`slot ${i < pl.maxHope ? 'open' : ''} ${i < pl.hope ? 'lit' : ''}`} style={{ transitionDelay: `${i * 35}ms` }}>
            <HopeGem filled={i < pl.hope} size={p === 0 ? 24 : 18} />
          </span>
        ))}
      </div>
    </div>
  );
}

function DeckPile({ p, count }: { p: PlayerId; count: number }) {
  const layers = count === 0 ? 0 : Math.min(5, Math.ceil(count / 6));
  return (
    <div className={`deck-pile ${p === 0 ? 'me' : 'foe'} ${count === 0 ? 'empty' : ''}`} data-ref={`deck${p}`} title={`덱 ${count}장`}>
      {Array.from({ length: layers }).map((_, i) => (
        <div key={i} className="deck-layer" style={{ transform: `translate(${(layers - 1 - i) * 2.2}px, ${(layers - 1 - i) * 2.2}px)` }}><CardBack /></div>
      ))}
      <span className="deck-count">{count}</span>
    </div>
  );
}

function History({ items, onHover }: { items: { key: number; cardId: string; player: PlayerId }[]; onHover: (v: any) => void }) {
  return (
    <div className="history">
      {items.map((it) => (
        <div key={it.key} className={`hist-item p${it.player}`} onPointerEnter={() => onHover({ cardId: it.cardId, locP: it.player })} onPointerLeave={() => onHover(null)}>
          <img src={cardArt(it.cardId)} alt="" draggable={false} />
        </div>
      ))}
    </div>
  );
}

function UnitView({ u, ready, targetable, aimed, attacking, neighbor, onDown, onHover }: {
  u: Unit; ready: boolean; targetable: boolean; aimed: boolean; attacking: boolean; neighbor?: boolean;
  onDown: (e: React.PointerEvent) => void; onHover: (v: any) => void;
}) {
  const def = card(u.cardId);
  const kw = (k: Keyword) => u.keywords.includes(k);
  const artKey = cardArtKey(u.cardId);
  const asleep = u.sleeping && !kw('charge') && !kw('rush');
  return (
    <div
      className={`unit f-${def.faction} ${kw('guard') ? 'guard' : ''} ${kw('stealth') ? 'stealth' : ''} ${kw('ward') ? 'ward' : ''} ${u.stunned ? 'stunned' : ''}
        ${ready ? 'ready' : ''} ${targetable ? 'targetable' : ''} ${aimed ? 'aimed' : ''} ${attacking ? 'attacking' : ''} ${neighbor ? 'neighbor' : ''} r-${def.rarity}`}
      data-ref={`u${u.uid}`}
      onPointerDown={onDown}
      onPointerEnter={() => onHover({ unit: u, cardId: u.cardId })}
      onPointerLeave={() => onHover(null)}
    >
      <div className="u-frame" style={{ clipPath: `path('${kw('guard') ? TOKEN.guard : TOKEN.arch}')` }}>
        <img src={cardArt(u.cardId)} alt="" draggable={false} className={isMono(artKey) ? 'mono' : ''} style={{ objectPosition: def.artPos ?? 'center 30%' }} />
        <div className="u-vignette" />
        {kw('stealth') && <div className="u-stealth" />}
        {u.stunned && <div className="u-stun">기절</div>}
      </div>
      {kw('ward') && <div className="u-ward" />}
      <TokenFrame faction={def.faction} rarity={def.rarity} guard={kw('guard')} atk={u.atk} hp={u.hp}
        atkCls={u.atk > (def.attack ?? 0) ? 'up' : u.atk < (def.attack ?? 0) ? 'down' : ''}
        hpCls={u.hp < u.maxHp ? 'down' : u.maxHp > (def.health ?? 0) ? 'up' : ''} />
      {def.rarity === 'legendary' && <div className="u-legend" />}
      <div className="u-icons">
        {kw('poison') && <span title="모르굴 독">☠</span>}
        {def.onDeath && <span title="유언">✝</span>}
        {(def.onTurnEnd || def.onTurnStart) && <span title="매 턴 발동">⟳</span>}
        {def.onDamaged && <span title="피해 시 발동">⚡</span>}
      </div>
      {asleep && <div className="u-zzz">z<small>z</small></div>}
    </div>
  );
}

function Preview({ pv, st }: { pv: { cardId?: string; unit?: Unit; heroP?: PlayerId; locP?: PlayerId; hand?: boolean }; st: GameState }) {
  if (pv.heroP !== undefined) {
    const pl = st.players[pv.heroP];
    const h = hero(pl.hero.heroId);
    return (
      <div className={`preview hero-preview side-${pv.heroP}`}>
        <div className="hp-title">{h.name}<small>{h.title}</small></div>
        <div className="hp-power"><b>{h.power.name}</b> <span className="cost-pill">{h.power.cost}</span><div><RulesText text={h.power.text} /></div></div>
        <div className="hp-stats">체력 {Math.max(0, pl.hero.hp)}/{pl.hero.maxHp}{pl.hero.armor ? ` · 방어도 ${pl.hero.armor}` : ''}</div>
        <div className="hp-stats">손패 {pl.hand.length} · 덱 {pl.deck.length} · 타락 {pl.corruption}/{CORRUPTION_MAX}</div>
        <div className="hp-hint">타락이 {CORRUPTION_MAX}에 도달하면 영웅이 8의 피해를 받고 0으로 돌아갑니다.</div>
      </div>
    );
  }
  if (!pv.cardId) return null;
  const def = card(pv.cardId);
  const kws = (pv.unit ? pv.unit.keywords : def.keywords ?? []) as Keyword[];
  const side = pv.unit ? pv.unit.owner : pv.locP ?? 0;
  return (
    <div className={`preview side-${side} ${pv.hand ? 'from-hand' : ''}`}>
      <CardView cardId={pv.cardId} big />
      {kws.length > 0 && (
        <div className="kw-list">
          {kws.map((k) => <div key={k}><b>{KW_NAME[k]}</b> {KW_DESC[k]}</div>)}
          {pv.unit?.stunned && <div><b>기절</b> 다음 자신의 턴에 공격할 수 없습니다.</div>}
        </div>
      )}
    </div>
  );
}

function TargetArrow({ from, to, kind, locked }: { from: { x: number; y: number }; to: { x: number; y: number }; kind: 'attack' | 'spell'; locked: boolean }) {
  const mx = (from.x + to.x) / 2, my = Math.min(from.y, to.y) - 90;
  const d = `M${from.x} ${from.y} Q ${mx} ${my} ${to.x} ${to.y}`;
  const ang = Math.atan2(to.y - my, to.x - mx) * 180 / Math.PI;
  return (
    <svg className={`target-arrow ${kind} ${locked ? 'locked' : ''}`} viewBox="0 0 1600 900">
      <path d={d} className="ta-glow" />
      <path d={d} className="ta-line" />
      <g transform={`translate(${to.x} ${to.y}) rotate(${ang})`}>
        <path d="M-6 -16 L22 0 L-6 16 L2 0 Z" className="ta-head" />
      </g>
      {locked && <circle cx={to.x} cy={to.y} r="34" className="ta-reticle" />}
    </svg>
  );
}
