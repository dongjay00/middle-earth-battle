// The battle: one Skia canvas sized to the device (400 design units tall), driven by the shared rules engine.
// Engine events are played back one by one (each carries the state right after it); sprites glide between
// snapshots, and effects (lunges, numbers, sparks) are fired from the events.
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { Pressable, StyleSheet, Text, useWindowDimensions, View } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';
import {
  BlurMask, Canvas, Circle, Group, Image, LinearGradient, Path, Rect, RoundedRect, Shadow, Skia, vec,
} from '@shopify/react-native-skia';
import { GestureDetector, usePanGesture } from 'react-native-gesture-handler';
import { Easing, useDerivedValue, useSharedValue, withRepeat, withTiming } from 'react-native-reanimated';
import { scheduleOnRN } from 'react-native-worklets';
import * as Haptics from 'expo-haptics';
import { sfx, setMood } from '../game/sound';
import {
  applyAction, attackTargets, canAttack, canPlay, canUsePower, card, costOf, createGame, chooseAction, hero,
  needsTarget, sameRef, validTargets, artKeyOfHero, STORY_RULES, CORRUPTION_MAX,
  type Action, type Difficulty, type GameState, type PlayerId, type Ref, type StampedEvent, type Setup,
} from '../game/shared';
import { foeHandXY, H, handXY, insertIndex, makeLayout, S, unitXY, type Layout } from '../game/layout';
import { CardSprite, cardImageMods } from '../gfx/CardSprite';
import { CardBackSprite, HeroSprite, HopeGem, LocationSprite, PowerSprite, UnitSprite } from '../gfx/BoardSprites';
import { Mover, registry } from '../gfx/Mover';
import { Baked } from '../gfx/bake';
import { EffectLayer, type Fx } from '../gfx/Effects';
import { Num, Txt } from '../gfx/text';
import { artMod, preload, texMod, uiMod, useSkImage } from '../gfx/images';
import {
  TUTORIAL_STEPS, tutorialAllows, tutorialStepDone, tutorialCan, tutorialFoeAction, type Focus, type TutorialStep,
} from '@meb/core/tutorial/tutorial';

const ME: PlayerId = 0, FOE: PlayerId = 1;
type DistOmit<T, K extends keyof any> = T extends unknown ? Omit<T, K> : never;
const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));

type Mode =
  | { k: 'idle' }
  | { k: 'hand'; uid: number; sx: number; sy: number; dragging: boolean }
  | { k: 'aim'; uid: number }
  | { k: 'target'; src: 'card' | 'power'; uid?: number; pos?: number };

export function Battle({ setup, difficulty, title, goal, onExit, autoplay, tutorial, winText }: {
  setup: Setup; difficulty: Difficulty; title?: string; goal?: string; autoplay?: boolean;
  /** Guided first battle: the coach walks through TUTORIAL_STEPS and only lets their actions through. */
  tutorial?: boolean;
  /** Line under 승리 on the result card. */
  winText?: string;
  onExit: (r: 'win' | 'lose' | 'quit' | 'retry') => void;
}) {
  const { width, height } = useWindowDimensions();
  const scale = height / H;
  const W = width / scale;
  const insets = useSafeAreaInsets();
  const L = useMemo(() => makeLayout(W, insets.left / scale, insets.right / scale), [W, insets.left, insets.right, scale]);

  // ── engine state & playback ────────────────────────────────
  const init = useMemo(() => createGame({ ...setup, seed: setup.seed ?? Math.floor(Math.random() * 1e9) }), []);
  const real = useRef<GameState>(init.state);
  const [view, setView] = useState<GameState>(init.events[0]?.after ?? init.state);
  const viewRef = useRef(view); viewRef.current = view;
  const queue = useRef<StampedEvent[]>([...init.events]);
  const running = useRef(false);
  const [busy, setBusy] = useState(true);
  const [ready, setReady] = useState(false);
  const alive = useRef(true);
  useEffect(() => { setMood('battle'); return () => { alive.current = false; }; }, []);
  const rules = setup.storyId ? STORY_RULES[setup.storyId] : undefined;

  const [fx, setFx] = useState<Fx[]>([]);
  const fxId = useRef(1);
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  const addFx = useCallback((f: DistOmit<Fx, 'id'>) => setFx((a) => [...a, { ...f, id: fxId.current++ } as Fx]), []);
  const removeFx = useCallback((id: number) => setFx((a) => a.filter((f) => f.id !== id)), []);
  const [banner, setBanner] = useState<{ text: string; sub?: string } | null>(null);
  const [cast, setCast] = useState<{ cardId: string; p: PlayerId } | null>(null);
  const [toast, setToast] = useState<string | null>(null);
  const [result, setResult] = useState<'win' | 'lose' | 'draw' | null>(null);

  // preload every image this battle can show, so nothing pops in during an animation
  useEffect(() => {
    const ids = new Set<string>();
    for (const p of init.state.players) {
      [...p.deck, ...p.hand].forEach((c) => ids.add(c.cardId));
      p.board.forEach((u) => ids.add(u.cardId));
    }
    const mods = [...ids].flatMap((id) => cardImageMods(id));
    for (const id of ids) {
      const c = card(id);
      if (c.type === 'unit') for (const r of ['', '_guard']) mods.push(uiMod(`token_${c.faction}_${c.rarity}${r}`));
      if (c.type === 'location') mods.push(uiMod(`location_${c.faction}`));
    }
    for (const p of init.state.players) {
      const h = hero(p.hero.heroId);
      mods.push(artMod(artKeyOfHero(p.hero.heroId)), uiMod(`hero_${h.faction}_me`), uiMod(`hero_${h.faction}_foe`), uiMod(`power_${h.faction}`), uiMod(`emblem_${h.faction}`));
    }
    mods.push(uiMod('card_back'), texMod('table'), texMod('mat'), texMod('leather'));
    preload(mods).then(() => { if (alive.current) setReady(true); });
  }, []);

  // where a reference currently sits on screen (in the shown state)
  const refPos = useCallback((r: Ref | null | undefined, st: GameState = viewRef.current) => {
    if (!r) return { x: L.boardCx, y: H / 2 };
    if (r.kind === 'hero') return L.heroPos[r.player];
    for (const p of [ME, FOE]) {
      const b = st.players[p].board;
      const i = b.findIndex((u) => u.uid === r.uid);
      if (i >= 0) return unitXY(L, p, i, b.length);
    }
    return { x: L.boardCx, y: H / 2 };
  }, [L]);
  const refId = (r: Ref) => (r.kind === 'hero' ? `h${r.player}` : `u${r.uid}`);

  const present = useCallback(async (se: StampedEvent) => {
    const ev = se.ev;
    const show = () => { if (alive.current) setView(se.after); };
    switch (ev.t) {
      case 'turn': {
        show();
        const mine = ev.player === ME;
        setBanner({ text: mine ? '나의 턴' : '상대의 턴' });
        if (mine) { sfx('horn', 0.8); Haptics.impactAsync(Haptics.ImpactFeedbackStyle.Light).catch(() => {}); } else sfx('page');
        await sleep(mine ? 950 : 700);
        setBanner(null);
        return;
      }
      case 'draw': show(); if (ev.player === ME) sfx('draw', 0.8); await sleep(ev.player === ME ? 230 : 120); if (ev.burned) addFx({ k: 'float', ...L.deckPos[ev.player], text: '불탐', color: '#ffb36b' }); return;
      case 'fatigue': show(); addFx({ k: 'float', ...L.heroPos[ev.player], text: `-${ev.amount}`, color: '#ff8a7a' }); await sleep(450); return;
      case 'play': {
        const def = card(ev.cardId);
        if (def.type === 'spell') sfx('spell'); else sfx('play');
        if (ev.player === FOE || def.type === 'spell') {
          setCast({ cardId: ev.cardId, p: ev.player });
          show();
          await sleep(ev.player === FOE ? 1100 : 650);
          setCast(null);
          await sleep(120);
        } else show();
        return;
      }
      case 'summon': show(); sfx('summon'); await sleep(280); registry.get(`u${ev.uid}`)?.pop(); return;
      case 'attack': {
        const to = refPos(ev.dst);
        registry.get(refId(ev.src))?.lunge(to.x, to.y);
        sfx('whoosh');
        await sleep(270);
        Haptics.impactAsync(Haptics.ImpactFeedbackStyle.Medium).catch(() => {});
        show();
        await sleep(180);
        return;
      }
      case 'damage': {
        const at = refPos(ev.target);
        if (ev.blocked) { sfx('block'); addFx({ k: 'float', ...at, text: '가호!', color: '#ffe9a0' }); }
        else {
          sfx(ev.amount >= 5 ? 'bigHit' : 'hit');
          if (ev.target.kind === 'hero' && ev.target.player === ME) Haptics.impactAsync(Haptics.ImpactFeedbackStyle.Heavy).catch(() => {});
          addFx({ k: 'float', ...at, text: `-${ev.amount}`, color: '#ff6a55' });
          addFx({ k: 'burst', ...at, color: '#ffb35a' });
          registry.get(refId(ev.target))?.shake();
        }
        show();
        await sleep(140);
        return;
      }
      case 'heal': sfx('heal'); addFx({ k: 'float', ...refPos(ev.target), text: `+${ev.amount}`, color: '#9dffab' }); show(); await sleep(160); return;
      case 'armor': sfx('block'); addFx({ k: 'float', ...L.heroPos[ev.player], text: `+${ev.amount}`, color: '#d8dde4' }); show(); await sleep(200); return;
      case 'buff': {
        const at = refPos({ kind: 'unit', uid: ev.uid });
        registry.get(`u${ev.uid}`)?.pop();
        sfx('buff');
        addFx({ k: 'burst', ...at, color: '#ffe9a0', n: 10 });
        show(); await sleep(200); return;
      }
      case 'keyword': registry.get(`u${ev.uid}`)?.pop(); show(); await sleep(160); return;
      case 'stun': sfx('block'); addFx({ k: 'burst', ...refPos({ kind: 'unit', uid: ev.uid }), color: '#8ac8ff' }); show(); await sleep(200); return;
      case 'death': sfx('death'); registry.get(`u${ev.uid}`)?.fade(); await sleep(340); show(); return;
      case 'projectile': {
        const a = ev.from ? refPos(ev.from) : L.heroPos[(real.current.active)];
        const b = refPos(ev.to);
        const color = { arrow: '#ffe2a0', fire: '#ff8a3a', shadow: '#b48aff', light: '#fff4c0' }[ev.style];
        sfx(ev.style === 'arrow' ? 'arrow' : ev.style === 'fire' ? 'fire' : ev.style === 'shadow' ? 'shadow' : 'spell');
        addFx({ k: 'bolt', x: a.x, y: a.y, tx: b.x, ty: b.y, color });
        await sleep(300); show(); return;
      }
      case 'aoe': {
        const color = { fire: '#ff7a2a', flood: '#6ab6ff', shadow: '#7a4ac0', light: '#fff2b0', quake: '#c8a060' }[ev.style];
        sfx(ev.style === 'fire' ? 'fire' : ev.style === 'shadow' ? 'shadow' : ev.style === 'quake' ? 'bigHit' : 'spell');
        addFx({ k: 'flash', color, W: L.W });
        await sleep(420); show(); return;
      }
      case 'power': sfx('spell'); show(); registry.get(`pw${ev.player}`)?.pop(); await sleep(320); return;
      case 'corruption': if (ev.amount > 0) sfx('corruption'); if (ev.amount > 0) addFx({ k: 'float', x: L.heroPos[ev.player].x - 50, y: L.heroPos[ev.player].y, text: `타락 ${ev.total}`, color: '#c89aff' }); show(); await sleep(200); return;
      case 'corrupted': {
        sfx('shadow'); show();
        addFx({ k: 'flash', color: '#5a2a8a', W: L.W });
        setBanner({ text: '반지가 주인을 삼킨다', sub: '타락이 한계에 이르렀습니다' });
        await sleep(1400); setBanner(null); return;
      }
      case 'location': show(); sfx('fire', 0.6); await sleep(500); return;
      case 'locationEnd': show(); sfx('page'); await sleep(200); return;
      case 'bounce': case 'steal': show(); sfx('whoosh'); await sleep(260); return;
      case 'discard': show(); sfx('page'); addFx({ k: 'float', ...L.heroPos[ev.player], text: '버림', color: '#e6d3a8' }); await sleep(260); return;
      case 'banner': show(); setBanner({ text: ev.text, sub: ev.sub }); await sleep(1500); setBanner(null); return;
      case 'gameover': {
        show();
        await sleep(600);
        setResult(ev.winner === 'draw' ? 'draw' : ev.winner === ME ? 'win' : 'lose');
        sfx(ev.winner === ME ? 'victory' : 'defeat');
        Haptics.notificationAsync(ev.winner === ME ? Haptics.NotificationFeedbackType.Success : Haptics.NotificationFeedbackType.Error).catch(() => {});
        return;
      }
      default: show(); await sleep(40);
    }
  }, [L, refPos, addFx]);

  const pump = useCallback(async () => {
    if (running.current || !ready) return;
    running.current = true; setBusy(true);
    while (queue.current.length && alive.current) await present(queue.current.shift()!);
    running.current = false;
    if (!alive.current) return;
    setView(real.current);
    setBusy(false);
  }, [present, ready]);
  useEffect(() => { if (ready) pump(); }, [ready]);

  // ── tutorial ──
  const [stepIdx, setStepIdx] = useState(0);
  const stepRef = useRef(0);
  const nextStep = () => { stepRef.current = Math.min(stepRef.current + 1, TUTORIAL_STEPS.length - 1); setStepIdx(stepRef.current); };
  const flashRef = useRef<(m: string) => void>(() => {});

  /** Apply an action. Returns null when the tutorial does not allow it right now. */
  const dispatch = useCallback((a: Action): boolean | null => {
    const step = tutorial && real.current.active === ME ? TUTORIAL_STEPS[stepRef.current] : undefined;
    if (step && !tutorialAllows(step, a, real.current)) { flashRef.current(step.hint ?? '안내를 따라 해 보세요'); return null; }
    const r = applyAction(real.current, a);
    if (!r.ok) return false;
    real.current = r.state;
    if (step && tutorialStepDone(step, r.state)) nextStep();
    queue.current.push(...r.events);
    pump();
    return true;
  }, [pump]);

  // the AI plays its turn once the screen has caught up
  useEffect(() => {
    if (busy || !ready || result) return;
    const s = real.current;
    if (s.winner !== null || (s.active !== FOE && !autoplay)) return;
    const t = setTimeout(() => {
      if (!alive.current) return;
      const s = real.current;
      dispatch(tutorial && s.active === FOE ? tutorialFoeAction(s) : chooseAction(s, difficulty));
    }, 520);
    return () => clearTimeout(t);
  }, [busy, ready, result, view]);

  // ── input ──────────────────────────────────────────────────
  const [mode, setModeState] = useState<Mode>({ k: 'idle' });
  const modeRef = useRef(mode);
  // touch events can arrive faster than React re-renders: keep the ref in step immediately
  const setMode = (m: Mode) => { modeRef.current = m; setModeState(m); };
  const insertRef = useRef<number | null>(null);
  const [insertAt, setInsertAtState] = useState<number | null>(null);
  const setInsertAt = (v: number | null) => { insertRef.current = v; setInsertAtState(v); };
  const [hoverRef, setHoverRef] = useState<string | null>(null);
  const [preview, setPreview] = useState<{ cardId: string; x: number } | null>(null);
  const [heroInfo, setHeroInfo] = useState<PlayerId | null>(null);
  const [askQuit, setAskQuit] = useState(false);
  const fxX = useSharedValue(0), fxY = useSharedValue(0);
  const myTurn = !busy && view.active === ME && view.winner === null && !result;

  const flash = (msg: string) => { setToast(msg); setTimeout(() => alive.current && setToast(null), 1300); };
  flashRef.current = flash;
  const step: TutorialStep | undefined = tutorial ? TUTORIAL_STEPS[stepIdx] : undefined;
  /** True when the tutorial step allows no action matching `pred`. */
  const tutBlocks = (pred: (a: Action) => boolean) => !!step && !tutorialCan(step, real.current, pred);
  const tutHint = () => {
    flash(step?.wait.k === 'tap' ? '안내를 읽고 ‘다음’을 눌러 주세요' : step?.hint ?? '안내를 따라 해 보세요');
    Haptics.notificationAsync(Haptics.NotificationFeedbackType.Warning).catch(() => {});
  };

  const hitHand = (x: number, y: number) => {
    const hand = view.players[ME].hand;
    for (let i = hand.length - 1; i >= 0; i--) {
      const p = handXY(L, i, hand.length);
      if (Math.abs(x - p.x) < 44 && y > p.y - 66) return hand[i].uid;
    }
    return null;
  };
  const hitRef = (x: number, y: number): Ref | null => {
    for (const p of [ME, FOE]) {
      const b = view.players[p].board;
      for (let i = 0; i < b.length; i++) {
        const q = unitXY(L, p, i, b.length);
        if (Math.abs(x - q.x) < 36 && Math.abs(y - q.y) < 44) return { kind: 'unit', uid: b[i].uid };
      }
      const h = L.heroPos[p];
      if (Math.hypot(x - h.x, y - h.y) < 42) return { kind: 'hero', player: p };
    }
    return null;
  };
  const inRect = (x: number, y: number, r: { x: number; y: number; w: number; h: number }) => x >= r.x && x <= r.x + r.w && y >= r.y && y <= r.y + r.h;

  const targetsNow = useMemo((): Ref[] => {
    const ok = (a: Action) => !step || tutorialAllows(step, a, view);
    if (mode.k === 'aim') {
      const u = view.players[ME].board.find((b) => b.uid === mode.uid);
      return u ? attackTargets(view, u).filter((t) => ok({ type: 'attack', attacker: u.uid, target: t })) : [];
    }
    if (mode.k === 'target') {
      if (mode.src === 'power') return validTargets(view, ME, hero(view.players[ME].hero.heroId).power.target).filter((t) => ok({ type: 'power', target: t }));
      const hc = view.players[ME].hand.find((h) => h.uid === mode.uid);
      return hc ? validTargets(view, ME, card(hc.cardId).target).filter((t) => ok({ type: 'play', uid: hc.uid, target: t, pos: mode.pos })) : [];
    }
    return [];
  }, [mode, view, stepIdx]);
  const isTarget = (r: Ref) => targetsNow.some((t) => sameRef(t, r));

  const down = (x: number, y: number) => {
    setPreview(null);
    setHeroInfo(null);
    const m = modeRef.current;
    if (m.k === 'target') {
      const r = hitRef(x, y);
      if (r && isTarget(r)) {
        if (m.src === 'power') dispatch({ type: 'power', target: r });
        else dispatch({ type: 'play', uid: m.uid!, target: r, pos: m.pos });
        Haptics.impactAsync(Haptics.ImpactFeedbackStyle.Medium).catch(() => {});
      }
      setMode({ k: 'idle' }); setInsertAt(null);
      return;
    }
    if (inRect(x, y, { x: L.menuBtn.x - 6, y: 0, w: L.menuBtn.w + 12, h: L.menuBtn.h + 16 })) { sfx('click'); setAskQuit(true); return; }
    const hu = hitHand(x, y);
    if (hu !== null) { setMode({ k: 'hand', uid: hu, sx: x, sy: y, dragging: false }); return; }
    const r = hitRef(x, y);
    if (r && r.kind === 'hero') { setHeroInfo(r.player); return; }
    if (r && r.kind === 'unit') {
      const u = view.players[ME].board.find((b) => b.uid === r.uid);
      if (u && myTurn && canAttack(view, u)) {
        if (tutBlocks((a) => a.type === 'attack' && a.attacker === u.uid)) { tutHint(); return; }
        setMode({ k: 'aim', uid: u.uid }); return;
      }
      const any = [...view.players[0].board, ...view.players[1].board].find((b) => b.uid === r.uid);
      if (any) setPreview({ cardId: any.cardId, x });
      return;
    }
    const pw = L.powerPos[ME];
    if (Math.hypot(x - pw.x, y - pw.y) < 26) {
      const h = hero(view.players[ME].hero.heroId);
      if (!myTurn) { setHeroInfo(ME); return; }
      if (!canUsePower(view, ME)) { flash(view.players[ME].hero.powerUsed ? '이번 턴에 이미 사용했습니다' : '희망이 부족합니다'); return; }
      if (tutBlocks((a) => a.type === 'power')) { tutHint(); return; }
      if (h.power.target && validTargets(view, ME, h.power.target).length) setMode({ k: 'target', src: 'power' });
      else dispatch({ type: 'power' });
      return;
    }
    if (inRect(x, y, L.endBtn) && myTurn) {
      if (tutBlocks((a) => a.type === 'end')) { tutHint(); return; }
      dispatch({ type: 'end' }); Haptics.selectionAsync().catch(() => {}); return;
    }
    const fpw = L.powerPos[FOE];
    if (Math.hypot(x - fpw.x, y - fpw.y) < 26) setHeroInfo(FOE);
  };

  const move = (x: number, y: number) => {
    const m = modeRef.current;
    if (m.k === 'hand') {
      // sliding sideways along the hand browses the cards; lifting the finger upward starts a drag
      if (!m.dragging && m.sy - y < 22) {
        const hu = y > H - 90 ? hitHand(x, y) : null;
        if (hu !== null && hu !== m.uid) { setMode({ ...m, uid: hu }); sfx('click', 0.25); }
        return;
      }
      if (!m.dragging) { setMode({ ...m, dragging: true }); sfx('whoosh', 0.4); }
      {
        const hc = view.players[ME].hand.find((h) => h.uid === m.uid);
        const overBoard = y < L.matB + 6;
        if (hc && card(hc.cardId).type === 'unit' && overBoard) {
          const at = insertIndex(L, x, view.players[ME].board.length);
          if (at !== insertRef.current) setInsertAt(at);
        } else if (insertRef.current !== null) setInsertAt(null);
      }
    } else if (m.k === 'aim') {
      const r = hitRef(x, y);
      const id = r && isTarget(r) ? (r.kind === 'hero' ? `h${r.player}` : `u${r.uid}`) : null;
      if (id !== hoverRef) setHoverRef(id);
    }
  };

  const up = (x: number, y: number) => {
    const m = modeRef.current;
    setHoverRef(null);
    if (m.k === 'hand') {
      const hc = view.players[ME].hand.find((h) => h.uid === m.uid);
      // a quick flick can end before any move event was handled: judge by where the finger was lifted too
      const dragged = m.dragging || m.sy - y > 40;
      if (!dragged || !hc) { setMode({ k: 'idle' }); setInsertAt(null); return; }
      const def = card(hc.cardId);
      const at = insertRef.current ?? insertIndex(L, x, view.players[ME].board.length);
      const pos = def.type === 'unit' ? at : undefined;
      if (y > L.matB + 10) { setMode({ k: 'idle' }); setInsertAt(null); return; }
      if (!myTurn) { setMode({ k: 'idle' }); setInsertAt(null); flash('상대의 턴입니다'); return; }
      if (!canPlay(view, ME, hc.uid)) {
        setMode({ k: 'idle' }); setInsertAt(null);
        sfx('block', 0.5);
        flash(costOf(view, ME, hc.uid) > view.players[ME].hope ? '희망이 부족합니다' : def.type === 'unit' ? '전장이 가득 찼습니다' : '지금은 낼 수 없습니다');
        Haptics.notificationAsync(Haptics.NotificationFeedbackType.Warning).catch(() => {});
        return;
      }
      if (tutBlocks((a) => a.type === 'play' && a.uid === hc.uid)) { setMode({ k: 'idle' }); setInsertAt(null); sfx('block', 0.5); tutHint(); return; }
      if (needsTarget(view, ME, hc.cardId)) { setMode({ k: 'target', src: 'card', uid: hc.uid, pos }); return; }
      setMode({ k: 'idle' }); setInsertAt(null);
      dispatch({ type: 'play', uid: hc.uid, pos });
      Haptics.impactAsync(Haptics.ImpactFeedbackStyle.Light).catch(() => {});
      return;
    }
    if (m.k === 'aim') {
      const r = hitRef(x, y);
      setMode({ k: 'idle' });
      if (r && isTarget(r)) dispatch({ type: 'attack', attacker: m.uid, target: r });
    }
  };

  const handlers = useRef({ down, move, up });
  handlers.current = { down, move, up };
  const jsDown = useCallback((x: number, y: number) => handlers.current.down(x, y), []);
  const jsMove = useCallback((x: number, y: number) => handlers.current.move(x, y), []);
  const jsUp = useCallback((x: number, y: number) => handlers.current.up(x, y), []);

  const pan = usePanGesture({
    minDistance: 0,
    onBegin: (e) => {
      'worklet';
      fxX.value = e.x / scale; fxY.value = e.y / scale;
      scheduleOnRN(jsDown, e.x / scale, e.y / scale);
    },
    onUpdate: (e) => {
      'worklet';
      fxX.value = e.x / scale; fxY.value = e.y / scale;
      scheduleOnRN(jsMove, e.x / scale, e.y / scale);
    },
    onFinalize: (e) => {
      'worklet';
      scheduleOnRN(jsUp, e.x / scale, e.y / scale);
    },
  });

  // ── drawing ────────────────────────────────────────────────
  const table = useSkImage(texMod('table'));
  const mat = useSkImage(texMod('mat'));
  const me = view.players[ME], foe = view.players[FOE];
  const draggingUid = mode.k === 'hand' && mode.dragging ? mode.uid : mode.k === 'target' && mode.src === 'card' ? mode.uid : null;
  const dragCard = draggingUid !== null ? me.hand.find((h) => h.uid === draggingUid) : undefined;
  const focusUid = mode.k === 'hand' && !mode.dragging ? mode.uid : null;
  const hand = me.hand.filter((h) => h.uid !== draggingUid);

  const dragTf = useDerivedValue(() => [{ translateX: fxX.value }, { translateY: fxY.value - 30 }, { scale: S.drag }, { translateX: -75 }, { translateY: -105 }]);
  const aimFrom = mode.k === 'aim' ? refPos({ kind: 'unit', uid: mode.uid }) : null;
  const arrow = useDerivedValue(() => {
    const p = Skia.PathBuilder.Make();
    if (!aimFrom) return p.detach();
    const x2 = fxX.value, y2 = fxY.value;
    const mx = (aimFrom.x + x2) / 2, my = Math.min(aimFrom.y, y2) - 40;
    p.moveTo(aimFrom.x, aimFrom.y).quadTo(mx, my, x2, y2);
    return p.detach();
  });

  const unitRow = (p: PlayerId) => {
    const b = view.players[p].board;
    const gap = p === ME && draggingUid !== null && dragCard && card(dragCard.cardId).type === 'unit' ? insertAt : null;
    return b.map((u, i) => {
      const q = unitXY(L, p, i, b.length, gap);
      const ready = myTurn && p === ME && canAttack(view, u) && mode.k !== 'target';
      const ref: Ref = { kind: 'unit', uid: u.uid };
      return (
        <Mover key={u.uid} id={`u${u.uid}`} x={q.x} y={q.y} s={S.unit} from={{ x: q.x, y: q.y - 30, s: S.unit * 1.5, o: 0 }}>
          <UnitSprite u={u} ready={ready && mode.k !== 'aim'} targetable={isTarget(ref)} aimed={hoverRef === `u${u.uid}`} />
        </Mover>
      );
    });
  };

  // ── tutorial coach ──
  // the coach moves on to the next step only once the action's animation has played out
  const [shownIdx, setShownIdx] = useState(0);
  const [coachHidden, setCoachHidden] = useState(false);
  useEffect(() => { if (!busy) setShownIdx(stepIdx); }, [busy, stepIdx]);
  useEffect(() => {
    // a step whose action became impossible (e.g. the unit it names died) is skipped
    if (step?.wait.k === 'act' && myTurn && !tutorialCan(step, real.current, () => true)) nextStep();
  }, [stepIdx, myTurn, view]);
  const shown = tutorial ? TUTORIAL_STEPS[shownIdx] : undefined;
  const coachOn = !!shown && !coachHidden && !result && !askQuit && view.turn > 0 && real.current.winner === null && real.current.active === ME && view.active === ME;
  const spot = coachOn && shown?.focus ? focusRect(shown.focus, view, L, hand) : null;
  const coachTop = !spot || spot.y + spot.h / 2 > 200 || shown?.focus?.k === 'end';
  const pulse = useSharedValue(0);
  useEffect(() => { pulse.value = withRepeat(withTiming(1, { duration: 750, easing: Easing.inOut(Easing.sin) }), -1, true); }, []);
  const spotOpacity = useDerivedValue(() => 0.55 + pulse.value * 0.45);

  if (!ready) {
    return <View style={[styles.fill, styles.loading]}><Text style={styles.loadingText}>전장을 준비하는 중…</Text></View>;
  }

  return (
    <View style={styles.fill}>
      <GestureDetector gesture={pan}>
        <Canvas style={{ width, height }}>
          <Group transform={[{ scale }]}>
            {/* table + battle mat */}
            {table && <Image image={table} x={0} y={0} width={L.W} height={H} fit="cover" />}
            <Rect x={0} y={0} width={L.W} height={H}>
              <LinearGradient start={vec(0, 0)} end={vec(0, H)} colors={['#0006', '#0000', '#0000', '#0007']} positions={[0, 0.25, 0.75, 1]} />
            </Rect>
            <Baked id={`matshadow${L.matL}:${L.matR}`} make={() => ({ x: L.matL - 40, y: L.matT - 30, w: L.matR - L.matL + 80, h: L.matB - L.matT + 80, element:
              <RoundedRect x={L.matL} y={L.matT} width={L.matR - L.matL} height={L.matB - L.matT} r={12} color="#000"><Shadow dx={0} dy={10} blur={16} color="#000d" shadowOnly /></RoundedRect> })} />
            {mat && (
              <Group clip={Skia.RRectXY(Skia.XYWHRect(L.matL, L.matT, L.matR - L.matL, L.matB - L.matT), 12, 12)}>
                <Image image={mat} x={L.matL} y={L.matT} width={L.matR - L.matL} height={L.matB - L.matT} fit="fill" />
              </Group>
            )}
            <Baked id={`matframe${L.matL}:${L.matR}`} make={() => ({ x: L.matL - 20, y: L.matT - 20, w: L.matR - L.matL + 40, h: L.matB - L.matT + 40, element: <MatFrame L={L} /> })} />
            <MatEmblem faction={hero(foe.hero.heroId).faction} x={L.boardCx} y={L.rowY[FOE]} />
            <MatEmblem faction={hero(me.hero.heroId).faction} x={L.boardCx} y={L.rowY[ME]} />

            {/* decks */}
            {([ME, FOE] as PlayerId[]).map((p) => {
              const n = view.players[p].deck.length;
              const d = L.deckPos[p];
              return (
                <Group key={`deck${p}`}>
                  {Array.from({ length: Math.min(4, Math.ceil(n / 8)) }, (_, i) => (
                    <Group key={i} transform={[{ translateX: d.x + i * 1.4 }, { translateY: d.y + i * 1.4 }, { scale: S.deck * 0.72 }]}><CardBackSprite /></Group>
                  ))}
                  <Circle cx={d.x - 34} cy={d.y + 28} r={11} color="#000" opacity={0.5} />
                  <Circle cx={d.x - 34} cy={d.y + 26} r={11} color="#1a0e05" />
                  <Circle cx={d.x - 34} cy={d.y + 26} r={11} color="#c9a24a" style="stroke" strokeWidth={1.2} />
                  <Num cx={d.x - 34} cy={d.y + 26} value={n} size={11} />
                </Group>
              );
            })}

            {/* locations */}
            {([ME, FOE] as PlayerId[]).map((p) => {
              const loc = view.players[p].location;
              const q = L.locPos[p];
              return loc
                ? <Mover key={`loc${p}${loc.cardId}`} x={q.x} y={q.y} s={S.loc} from={{ x: q.x, y: q.y, s: S.loc * 1.6, o: 0 }}><LocationSprite cardId={loc.cardId} turns={loc.turnsLeft} /></Mover>
                : <Circle key={`loc${p}`} cx={q.x} cy={q.y} r={22} color="#c9a24a" style="stroke" strokeWidth={1} opacity={0.25} />;
            })}

            {/* heroes and powers */}
            {([FOE, ME] as PlayerId[]).map((p) => {
              const pl = view.players[p];
              const h = hero(pl.hero.heroId);
              const ref: Ref = { kind: 'hero', player: p };
              return (
                <Group key={`hero${p}`}>
                  <Mover id={`h${p}`} x={L.heroPos[p].x} y={L.heroPos[p].y} s={S.hero}>
                    <HeroSprite heroId={pl.hero.heroId} side={p === ME ? 'me' : 'foe'} hp={Math.max(0, pl.hero.hp)} maxHp={pl.hero.maxHp} armor={pl.hero.armor} corruption={pl.corruption}
                      targetable={isTarget(ref)} aimed={hoverRef === `h${p}`} />
                  </Mover>
                  <Mover id={`pw${p}`} x={L.powerPos[p].x} y={L.powerPos[p].y} s={S.power}>
                    <PowerSprite faction={h.faction} cost={h.power.cost} name={h.power.name} used={pl.hero.powerUsed} usable={p === ME && myTurn && canUsePower(view, ME)} />
                  </Mover>
                </Group>
              );
            })}

            {/* units */}
            {unitRow(FOE)}
            {unitRow(ME)}

            {/* hope */}
            <HopeBar p={ME} st={view} L={L} />
            <HopeBar p={FOE} st={view} L={L} />

            {/* end turn */}
            <EndButton L={L} mine={view.active === ME && !result} glow={myTurn && !anyMoves(view)} />

            {/* menu */}
            <PlateButton x={L.menuBtn.x} y={L.menuBtn.y} w={L.menuBtn.w} h={L.menuBtn.h} label="나가기" />

            {/* opponent hand */}
            {foe.hand.map((c, i) => {
              const q = foeHandXY(L, i, foe.hand.length);
              return (
                <Mover key={c.uid} x={q.x} y={q.y} s={S.back} r={q.r} from={{ ...L.deckPos[FOE], s: S.back * 0.8, r: 90 }}>
                  <CardBackSprite />
                </Mover>
              );
            })}

            {/* my hand */}
            {hand.map((c, i) => {
              const q = handXY(L, i, hand.length);
              const focused = focusUid === c.uid;
              const playable = myTurn && canPlay(view, ME, c.uid);
              return (
                <Mover key={c.uid} x={focused ? Math.min(Math.max(q.x, 100), L.W - 100) : q.x} y={focused ? H - 132 : q.y} s={focused ? 1.12 : S.hand} r={focused ? 0 : q.r}
                  from={{ ...L.deckPos[ME], s: S.deck, r: -20 }} dur={focused ? 180 : 340}>
                  <Group transform={[{ translateX: -75 }, { translateY: -105 }]}>
                    {playable && <Baked id="handglow" make={() => ({ x: -24, y: -24, w: 198, h: 258, element:
                      <RoundedRect x={-3} y={-3} width={156} height={216} r={13} color="#7dff8a" opacity={0.85}><BlurMask blur={9} style="outer" /></RoundedRect> })} />}
                    <CardSprite cardId={c.cardId} cost={costOf(view, ME, c.uid)} />
                  </Group>
                </Mover>
              );
            })}

            {/* the card being dragged follows the finger on the UI thread */}
            {dragCard && mode.k === 'hand' && (
              <Group transform={dragTf}><CardSprite cardId={dragCard.cardId} cost={costOf(view, ME, dragCard.uid)} /></Group>
            )}
            {mode.k === 'target' && mode.src === 'card' && dragCard && (
              <Group transform={[{ translateX: L.W - 70 }, { translateY: 300 }, { scale: 0.62 }, { translateX: -75 }, { translateY: -105 }]}>
                <CardSprite cardId={dragCard.cardId} cost={costOf(view, ME, dragCard.uid)} />
              </Group>
            )}

            {/* attack arrow */}
            {aimFrom && (
              <Group>
                <Path path={arrow} color="#ff5a3a" style="stroke" strokeWidth={10} strokeCap="round" opacity={0.3} />
                <Path path={arrow} color="#ffd0b0" style="stroke" strokeWidth={3.2} strokeCap="round" />
              </Group>
            )}

            <EffectLayer items={fx} remove={removeFx} />

            {/* cast card (opponent plays, spells) */}
            {cast && (
              <Mover key={`cast${cast.cardId}${cast.p}`} x={cast.p === FOE ? L.W - 150 : L.boardCx} y={H / 2 - 10} s={1.25}
                from={{ x: cast.p === FOE ? 150 : L.boardCx, y: cast.p === FOE ? 0 : H, s: 0.4, o: 0 }} dur={300}>
                <Group transform={[{ translateX: -75 }, { translateY: -105 }]}><CardSprite cardId={cast.cardId} /></Group>
              </Mover>
            )}

            {/* tap preview */}
            {preview && (
              <Group transform={[{ translateX: preview.x < L.W / 2 ? preview.x + 150 : preview.x - 150 }, { translateY: H / 2 }, { scale: S.preview * 0.82 }, { translateX: -75 }, { translateY: -105 }]}>
                <CardSprite cardId={preview.cardId} />
              </Group>
            )}

            {/* targeting hint */}
            {mode.k === 'target' && (
              <Txt x={L.boardCx - 150} y={L.matT - 14} centerY text="대상을 선택하세요 · 빈 곳을 누르면 취소" size={12} width={300} weight={700} color="#f3d98b" stroke={{ color: '#000', width: 3 }} />
            )}

            {banner && <Banner L={L} text={banner.text} sub={banner.sub} />}
            {!tutorial && myTurn && view.turnsTaken[ME] <= 2 && mode.k === 'idle' && !preview && !toast && (
              <Txt x={L.matL} y={H - 66} size={10} width={Math.max(160, L.boardCx - 70 - L.matL)} lineHeight={1.3} weight={700} color="#f3e6c4" align="left" stroke={{ color: '#000', width: 3 }}
                text={view.turnsTaken[ME] <= 1 ? '손패를 누른 채 위로 끌어 전장에 놓으세요.\n옆으로 밀면 카드를 훑어봅니다.' : '내 하수인에서 적에게 끌어 공격하세요.\n무엇이든 누르면 자세히 봅니다.'} />
            )}
            {toast && <Txt x={L.boardCx - 140} y={L.matB - 24} centerY text={toast} size={15} width={280} weight={800} color="#ffe2d0" stroke={{ color: '#3a0a04', width: 4 }} />}
            {title && <Objective L={L} title={title} goal={goal} survive={rules?.surviveTurns ? Math.max(0, rules.surviveTurns - view.turnsTaken[0] + (view.active === ME ? 1 : 0)) : null} />}

            {/* tutorial spotlight: a pulsing gilt ring; while the coach is only talking, the rest of the table dims */}
            {coachOn && shown && (spot ? (
              <Group>
                {shown.wait.k === 'tap' && (
                  <Group opacity={0.66}>
                    <Rect x={0} y={0} width={L.W} height={Math.max(0, spot.y)} color="#000" />
                    <Rect x={0} y={spot.y + spot.h} width={L.W} height={Math.max(0, H - spot.y - spot.h)} color="#000" />
                    <Rect x={0} y={spot.y} width={Math.max(0, spot.x)} height={spot.h} color="#000" />
                    <Rect x={spot.x + spot.w} y={spot.y} width={Math.max(0, L.W - spot.x - spot.w)} height={spot.h} color="#000" />
                  </Group>
                )}
                <Group opacity={spotOpacity}>
                  <RoundedRect x={spot.x - 2} y={spot.y - 2} width={spot.w + 4} height={spot.h + 4} r={14} color="#ffb84a" style="stroke" strokeWidth={6} opacity={0.35} />
                  <RoundedRect x={spot.x} y={spot.y} width={spot.w} height={spot.h} r={12} color="#ffd76a" style="stroke" strokeWidth={2} />
                </Group>
              </Group>
            ) : shown.wait.k === 'tap' && <Rect x={0} y={0} width={L.W} height={H} color="#000" opacity={0.66} />)}
          </Group>
        </Canvas>
      </GestureDetector>

      {coachOn && shown && (
        <Coach step={shown} n={shownIdx + 1} total={TUTORIAL_STEPS.length}
          style={{ left: (L.boardCx + 100) * scale, right: Math.max(insets.right, 8), ...(coachTop ? { top: 6 * scale } : { bottom: 6 * scale }) }}
          onNext={() => { sfx('page'); if (shown.wait.k === 'free') setCoachHidden(true); else nextStep(); }}
          onSkip={() => { sfx('click'); setAskQuit(true); }} />
      )}

      {heroInfo !== null && <HeroInfo st={view} p={heroInfo} onClose={() => setHeroInfo(null)} />}
      {askQuit && !result && (
        <View style={styles.result}>
          <Text style={styles.askTitle}>전투를 그만두시겠습니까?</Text>
          <Text style={styles.resultSub}>{tutorial ? '튜토리얼은 메뉴에서 언제든 다시 할 수 있습니다.' : setup.storyId ? '이 장은 다시 도전할 수 있습니다.' : '패배로 기록됩니다.'}</Text>
          <View style={styles.resultRow}>
            <Pressable style={styles.btn} onPress={() => setAskQuit(false)}><Text style={styles.btnText}>계속 싸우기</Text></Pressable>
            <Pressable style={styles.btn} onPress={() => onExit('quit')}><Text style={styles.btnText}>나가기</Text></Pressable>
          </View>
        </View>
      )}
      {result && (
        <View style={styles.result}>
          <Text style={[styles.resultTitle, { color: result === 'win' ? '#f3d98b' : '#e0a090' }]}>{result === 'win' ? '승리' : result === 'lose' ? '패배' : '무승부'}</Text>
          <Text style={styles.resultSub}>{result === 'win' && winText ? winText : result === 'win' && rules?.surviveWinText && view.players[FOE].hero.hp > 0 ? rules.surviveWinText : result === 'win' ? '가운데땅에 다시 빛이 비칩니다.' : result === 'lose' ? '어둠이 짙어졌습니다. 다시 일어서십시오.' : '두 군세가 함께 쓰러졌습니다.'}</Text>
          <View style={styles.resultRow}>
            <Pressable style={styles.btn} onPress={() => onExit('retry')}><Text style={styles.btnText}>다시 하기</Text></Pressable>
            <Pressable style={styles.btn} onPress={() => onExit(result === 'win' ? 'win' : 'lose')}><Text style={styles.btnText}>메뉴로</Text></Pressable>
          </View>
        </View>
      )}
    </View>
  );
}

/** Where the tutorial coach points, in design units. */
function focusRect(f: Focus, st: GameState, L: Layout, hand: { uid: number; cardId: string }[]): { x: number; y: number; w: number; h: number } | null {
  const box = (cx: number, cy: number, hw: number, hh: number) => ({ x: cx - hw, y: cy - hh, w: hw * 2, h: hh * 2 });
  const unitBox = (p: PlayerId, i: number, n: number) => { const q = unitXY(L, p, i, n); return box(q.x, q.y, 37, 46); };
  const union = (bs: { x: number; y: number; w: number; h: number }[]) => {
    if (!bs.length) return null;
    const l = Math.min(...bs.map((b) => b.x)), t = Math.min(...bs.map((b) => b.y));
    const r = Math.max(...bs.map((b) => b.x + b.w)), b = Math.max(...bs.map((q) => q.y + q.h));
    return { x: l, y: t, w: r - l, h: b - t };
  };
  const handBox = (i: number) => { const q = handXY(L, i, hand.length); return { x: q.x - 46, y: q.y - 64, w: 92, h: H - (q.y - 64) + 4 }; };
  switch (f.k) {
    case 'hero': return box(L.heroPos[f.p].x, L.heroPos[f.p].y, 48, 48);
    case 'power': return box(L.powerPos[f.p].x, L.powerPos[f.p].y, 26, 28);
    case 'deck': return box(L.deckPos[f.p].x, L.deckPos[f.p].y + 20, 40, 44);
    case 'hope': { const o = L.hopePos[f.p], m = f.p === ME; return { x: o.x - 9, y: o.y - (m ? 23 : 20), w: (m ? 19 : 16) * 10 + 56, h: m ? 46 : 40 }; }
    case 'end': return { x: L.endBtn.x - 5, y: L.endBtn.y - 5, w: L.endBtn.w + 10, h: L.endBtn.h + 10 };
    case 'row': { const b = st.players[f.p].board; return union(b.map((_, i) => unitBox(f.p, i, b.length))); }
    case 'unit': { const b = st.players[f.p].board; const i = b.findIndex((u) => u.cardId === f.cardId); return i < 0 ? null : unitBox(f.p, i, b.length); }
    case 'handCard': { const i = hand.findIndex((h) => h.cardId === f.cardId); return i < 0 ? null : handBox(i); }
    case 'hand': return union(hand.map((_, i) => handBox(i)));
  }
}

/** The tutorial coach: a parchment note with the lesson, and 다음 when the step is only to read. */
function Coach({ step, n, total, style, onNext, onSkip }: {
  step: TutorialStep; n: number; total: number; style: object; onNext: () => void; onSkip: () => void;
}) {
  return (
    <View style={[styles.coach, style]}>
      <View style={styles.coachHead}>
        <Text style={styles.coachCount}>튜토리얼 {n}/{total}</Text>
        <Pressable onPress={onSkip} hitSlop={8}><Text style={styles.coachSkip}>그만두기</Text></Pressable>
      </View>
      <Text style={styles.coachTitle}>{step.title}</Text>
      {step.text.split('\n').map((line, i) => (
        <Text key={i} style={styles.coachText}>
          {line.split(/«|»/).map((part, j) => (j % 2 ? <Text key={j} style={styles.coachEm}>{part}</Text> : part))}
        </Text>
      ))}
      {step.wait.k === 'act'
        ? <Text style={styles.coachDo}>▸ 직접 해 보세요</Text>
        : (
          <Pressable onPress={onNext} hitSlop={6} style={({ pressed }) => [styles.coachBtn, pressed && { opacity: 0.7 }]}>
            <Text style={styles.coachBtnText}>{step.wait.k === 'free' ? '알겠어요' : '다음 ▸'}</Text>
          </Pressable>
        )}
    </View>
  );
}

/** Any useful move left this turn (used to make the end-turn button glow when nothing else is possible). */
function anyMoves(s: GameState) {
  const pl = s.players[ME];
  if (pl.hand.some((h) => canPlay(s, ME, h.uid))) return true;
  if (pl.board.some((u) => canAttack(s, u))) return true;
  return canUsePower(s, ME);
}

const GOLD = ['#fff6cf', '#f0cf72', '#c38f2c', '#e9c46a', '#8a5a14'];
const GOLD_AT = [0, 0.25, 0.55, 0.7, 1];

/** The battle mat's furniture: inner shadow, gilt rim, ruled border, centre line with a compass, metal corners. */
function MatFrame({ L }: { L: Layout }) {
  const x = L.matL, y = L.matT, w = L.matR - L.matL, h = L.matB - L.matT;
  const rr = Skia.RRectXY(Skia.XYWHRect(x, y, w, h), 12, 12);
  const midY = (L.rowY[0] + L.rowY[1]) / 2;
  const corner = Skia.Path.MakeFromSVGString('M0 34V8Q0 0 8 0H34L28 6H10Q6 6 6 10V28Z')!;
  const compass = Skia.Path.MakeFromSVGString('M0 -16L2.5 -2.5L16 0L2.5 2.5L0 16L-2.5 2.5L-16 0L-2.5 -2.5Z')!;
  return (
    <Group>
      {/* inner shadow along the edges of the parchment */}
      <Group clip={rr}>
        <RoundedRect x={x} y={y} width={w} height={h} r={12} color="#3a2208" style="stroke" strokeWidth={14} opacity={0.55}><BlurMask blur={9} style="normal" /></RoundedRect>
      </Group>
      {/* ruled inner border */}
      <RoundedRect x={x + 9} y={y + 9} width={w - 18} height={h - 18} r={8} color="#5a3a14" style="stroke" strokeWidth={0.9} opacity={0.5} />
      <RoundedRect x={x + 13} y={y + 13} width={w - 26} height={h - 26} r={6} color="#5a3a14" style="stroke" strokeWidth={0.5} opacity={0.35} />
      {/* centre line and compass rose */}
      <Rect x={x + 34} y={midY - 0.5} width={w / 2 - 58} height={1} color="#5a3a14" opacity={0.5} />
      <Rect x={x + w / 2 + 24} y={midY - 0.5} width={w / 2 - 58} height={1} color="#5a3a14" opacity={0.5} />
      <Group transform={[{ translateX: x + w / 2 }, { translateY: midY }]} opacity={0.6}>
        <Circle cx={0} cy={0} r={13} color="#5a3a14" style="stroke" strokeWidth={0.8} />
        <Path path={compass} color="#5a3a1440" />
        <Path path={compass} color="#5a3a14" style="stroke" strokeWidth={0.7} />
      </Group>
      {/* gilt rim with a dark outer edge */}
      <RoundedRect x={x - 3} y={y - 3} width={w + 6} height={h + 6} r={14} color="#1a0d05" style="stroke" strokeWidth={3} />
      <RoundedRect x={x - 0.5} y={y - 0.5} width={w + 1} height={h + 1} r={12} style="stroke" strokeWidth={2.4}>
        <LinearGradient start={vec(0, y)} end={vec(0, y + h)} colors={GOLD} positions={GOLD_AT} />
      </RoundedRect>
      {/* metal corner brackets */}
      {[[x - 4, y - 4, 1, 1], [x + w + 4, y - 4, -1, 1], [x - 4, y + h + 4, 1, -1], [x + w + 4, y + h + 4, -1, -1]].map(([cx, cy, sx, sy], i) => (
        <Group key={i} transform={[{ translateX: cx }, { translateY: cy }, { scaleX: sx * 0.62 }, { scaleY: sy * 0.62 }]}>
          <Path path={corner}>
            <LinearGradient start={vec(0, 0)} end={vec(34, 34)} colors={GOLD} positions={GOLD_AT} />
            <Shadow dx={1.5 * sx} dy={2.5 * sy} blur={2} color="#000b" />
          </Path>
          <Path path={corner} color="#1a1008" style="stroke" strokeWidth={1} />
          <Circle cx={9} cy={9} r={2.4} color="#2a1606" />
        </Group>
      ))}
    </Group>
  );
}

/** A small dark plate with a gold rim and a top highlight (HUD buttons). */
function PlateButton({ x, y, w, h, label }: { x: number; y: number; w: number; h: number; label: string }) {
  return (
    <Group>
      <RoundedRect x={x} y={y} width={w} height={h} r={5}>
        <LinearGradient start={vec(0, y)} end={vec(0, y + h)} colors={['#4a2c14', '#24140a', '#140a04']} />
        <Shadow dx={0} dy={3} blur={4} color="#000c" />
      </RoundedRect>
      <RoundedRect x={x + 0.5} y={y + 0.5} width={w - 1} height={h - 1} r={4.5} style="stroke" strokeWidth={1.2}>
        <LinearGradient start={vec(0, y)} end={vec(0, y + h)} colors={GOLD} positions={GOLD_AT} />
      </RoundedRect>
      <Rect x={x + 4} y={y + 2} width={w - 8} height={0.8} color="#ffffff" opacity={0.18} />
      <Txt x={x} y={y + h / 2} centerY text={label} size={11} width={w} weight={800} color="#f3d98b" stroke={{ color: '#000', width: 2 }} />
    </Group>
  );
}

function MatEmblem({ faction, x, y }: { faction: string; x: number; y: number }) {
  const img = useSkImage(uiMod(`emblem_${faction}`));
  if (!img) return null;
  const sz = 84;
  return <Image image={img} x={x - sz / 2 - 12 * (sz / 100)} y={y - sz / 2 - 12 * (sz / 100)} width={sz * 1.24} height={sz * 1.24} fit="fill" opacity={0.09} />;
}

function Objective({ L, title, goal, survive }: { L: Layout; title: string; goal?: string; survive: number | null }) {
  const x = L.menuBtn.x + L.menuBtn.w + 8;
  return (
    <Group>
      <RoundedRect x={x} y={8} width={196} height={goal ? 52 : 22} r={5}>
        <LinearGradient start={vec(0, 8)} end={vec(0, 60)} colors={['#2a1a0cf0', '#140c06f0']} />
        <Shadow dx={0} dy={3} blur={5} color="#000c" />
      </RoundedRect>
      <RoundedRect x={x + 0.5} y={8.5} width={195} height={goal ? 51 : 21} r={4.5} color="#c9a24a" style="stroke" strokeWidth={1} opacity={0.8} />
      <Txt x={x + 8} y={19} centerY text={title} size={11} width={180} weight={800} color="#f3d98b" align="left" />
      {goal && <Txt x={x + 8} y={30} text={goal} size={8.6} width={survive !== null ? 140 : 180} lineHeight={1.2} color="#e6d3a8" align="left" />}
      {survive !== null && (
        <Group>
          <Txt x={x + 150} y={32} centerY text="남은 턴" size={7.5} width={40} color="#c9b48a" />
          <Num cx={x + 170} cy={47} value={survive} size={15} color="#f3d98b" />
        </Group>
      )}
    </Group>
  );
}

function HeroInfo({ st, p, onClose }: { st: GameState; p: PlayerId; onClose: () => void }) {
  const pl = st.players[p];
  const h = hero(pl.hero.heroId);
  return (
    <Pressable style={styles.infoWrap} onPress={onClose}>
      <View style={styles.info}>
        <Text style={styles.infoName}>{h.name}</Text>
        <Text style={styles.infoTitle}>{h.title}</Text>
        <Text style={styles.infoPower}>{h.power.name} <Text style={styles.infoCost}>({h.power.cost})</Text></Text>
        <Text style={styles.infoText}>{h.power.text}</Text>
        <Text style={styles.infoStats}>체력 {pl.hero.hp}/{pl.hero.maxHp}{pl.hero.armor ? ` · 방어도 ${pl.hero.armor}` : ''} · 타락 {pl.corruption}/{CORRUPTION_MAX} · 덱 {pl.deck.length}장 · 손패 {pl.hand.length}장</Text>
        <Text style={styles.infoHint}>타락이 {CORRUPTION_MAX}에 이르면 반지가 주인을 삼켜 큰 피해를 입습니다.</Text>
      </View>
    </Pressable>
  );
}

function HopeBar({ p, st, L }: { p: PlayerId; st: GameState; L: Layout }) {
  const pl = st.players[p];
  const o = L.hopePos[p];
  const mine = p === ME;
  const gx = (i: number) => o.x + 44 + i * (mine ? 19 : 16);
  return (
    <Group>
      <RoundedRect x={o.x + 28} y={o.y - 12} width={(mine ? 19 : 16) * 10 + 16} height={24} r={12}>
        <LinearGradient start={vec(0, o.y - 12)} end={vec(0, o.y + 12)} colors={['#05030188', '#1a0e05ee', '#2a1808ee']} />
        <Shadow dx={0} dy={2} blur={3} color="#000a" />
      </RoundedRect>
      <RoundedRect x={o.x + 30} y={o.y - 10} width={(mine ? 19 : 16) * 10 + 12} height={20} r={10} color="#000" style="stroke" strokeWidth={2} opacity={0.5}><BlurMask blur={2} style="normal" /></RoundedRect>
      <RoundedRect x={o.x + 28} y={o.y - 12} width={(mine ? 19 : 16) * 10 + 16} height={24} r={12} style="stroke" strokeWidth={1.4}>
        <LinearGradient start={vec(0, o.y - 12)} end={vec(0, o.y + 12)} colors={GOLD} positions={GOLD_AT} />
      </RoundedRect>
      {Array.from({ length: 10 }, (_, i) => <HopeGem key={i} x={gx(i)} y={o.y} lit={i < pl.hope} open={i < pl.maxHope} size={mine ? 0.85 : 0.7} />)}
      <Circle cx={o.x + 14} cy={o.y} r={mine ? 19 : 16}>
        <LinearGradient start={vec(o.x, o.y - 18)} end={vec(o.x, o.y + 18)} colors={['#5aa0e0', '#163c6e']} />
      </Circle>
      <Circle cx={o.x + 14} cy={o.y} r={(mine ? 19 : 16) + 1} style="stroke" strokeWidth={3}>
        <LinearGradient start={vec(o.x, o.y - 20)} end={vec(o.x, o.y + 20)} colors={GOLD} positions={GOLD_AT} />
        <Shadow dx={0} dy={2} blur={3} color="#000b" />
      </Circle>
      <Circle cx={o.x + 10} cy={o.y - 7} r={mine ? 6 : 5} color="#ffffff" opacity={0.25}><BlurMask blur={3} style="normal" /></Circle>
      <Num cx={o.x + 14} cy={o.y} value={`${pl.hope}/${pl.maxHope}`} size={mine ? 12 : 10} />
    </Group>
  );
}

function EndButton({ L, mine, glow }: { L: Layout; mine: boolean; glow: boolean }) {
  const b = L.endBtn;
  return (
    <Group>
      {glow && <RoundedRect x={b.x - 2} y={b.y - 2} width={b.w + 4} height={b.h + 4} r={b.h / 2} color="#7dff8a"><BlurMask blur={10} style="outer" /></RoundedRect>}
      <RoundedRect x={b.x} y={b.y} width={b.w} height={b.h} r={b.h / 2}>
        <LinearGradient start={vec(0, b.y)} end={vec(0, b.y + b.h)} colors={mine ? ['#5fbf6a', '#1f6a2c'] : ['#5a5048', '#2a2420']} />
        <Shadow dx={0} dy={4} blur={6} color="#000b" />
      </RoundedRect>
      <RoundedRect x={b.x + 4} y={b.y + 3} width={b.w - 8} height={b.h * 0.38} r={b.h * 0.19} color="#ffffff" opacity={mine ? 0.28 : 0.12} />
      <RoundedRect x={b.x - 1} y={b.y - 1} width={b.w + 2} height={b.h + 2} r={b.h / 2 + 1} style="stroke" strokeWidth={2.6}>
        <LinearGradient start={vec(0, b.y)} end={vec(0, b.y + b.h)} colors={mine ? GOLD : ['#b8b0a0', '#6a6258', '#3a342c']} positions={mine ? GOLD_AT : undefined} />
      </RoundedRect>
      <RoundedRect x={b.x - 3} y={b.y - 3} width={b.w + 6} height={b.h + 6} r={b.h / 2 + 3} color="#120a04" style="stroke" strokeWidth={1.6} />
      <Txt x={b.x} y={b.y + b.h / 2} centerY text={mine ? '턴 종료' : '상대 턴'} size={14} width={b.w} weight={800} color={mine ? '#fff' : '#c8b8a0'} stroke={{ color: '#0008', width: 2.5 }} letterSpacing={2} />
    </Group>
  );
}

function Banner({ L, text, sub }: { L: Layout; text: string; sub?: string }) {
  return (
    <Mover x={L.boardCx} y={H / 2 - 4} s={1} from={{ x: L.boardCx, y: H / 2 - 4, s: 0.7, o: 0 }} dur={260}>
      <Rect x={-L.W / 2} y={-34} width={L.W} height={68}>
        <LinearGradient start={vec(-L.W / 2, 0)} end={vec(L.W / 2, 0)} colors={['#0000', '#000c', '#000c', '#0000']} positions={[0, 0.3, 0.7, 1]} />
      </Rect>
      <Rect x={-260} y={-34} width={520} height={1} color="#d4a94a" opacity={0.7} />
      <Rect x={-260} y={33} width={520} height={1} color="#d4a94a" opacity={0.7} />
      <Txt x={-300} y={sub ? -8 : 0} centerY text={text} size={30} width={600} weight={800} color="#f3d98b" stroke={{ color: '#000', width: 4 }} letterSpacing={6} />
      {sub && <Txt x={-300} y={20} centerY text={sub} size={13} width={600} color="#e6d3a8" />}
    </Mover>
  );
}

const styles = StyleSheet.create({
  fill: { flex: 1, backgroundColor: '#0d0906' },
  loading: { alignItems: 'center', justifyContent: 'center' },
  loadingText: { color: '#c9a24a', fontFamily: 'Myeongjo-Bold', fontSize: 16, letterSpacing: 2 },
  result: { ...StyleSheet.absoluteFill, backgroundColor: '#000b', alignItems: 'center', justifyContent: 'center' },
  resultTitle: { fontFamily: 'Myeongjo-ExtraBold', fontSize: 64, letterSpacing: 16 },
  resultSub: { fontFamily: 'Myeongjo', fontSize: 16, color: '#e6d3a8', marginTop: 6 },
  resultRow: { flexDirection: 'row', gap: 16, marginTop: 26 },
  btn: { paddingHorizontal: 26, paddingVertical: 12, borderWidth: 1, borderColor: '#c9a24a', backgroundColor: '#2a1a0a', borderRadius: 4 },
  btnText: { fontFamily: 'Myeongjo-Bold', fontSize: 16, color: '#f3d98b', letterSpacing: 2 },
  coach: { position: 'absolute', paddingHorizontal: 11, paddingTop: 6, paddingBottom: 7, backgroundColor: '#ecdcb6', borderRadius: 4,
    borderWidth: 1.5, borderColor: '#6b4612', boxShadow: '0 0 0 2px #2a1606, 0 0 0 3.5px #c9a24a, 0 10px 24px #000000cc' },
  coachHead: { flexDirection: 'row', justifyContent: 'space-between', alignItems: 'center' },
  coachCount: { fontFamily: 'Myeongjo-Bold', fontSize: 9.5, letterSpacing: 1.5, color: '#7a5420' },
  coachSkip: { fontFamily: 'Myeongjo', fontSize: 10, color: '#7a5420', textDecorationLine: 'underline' },
  coachTitle: { fontFamily: 'Myeongjo-ExtraBold', fontSize: 13.5, color: '#3b2208', marginTop: 1, marginBottom: 2 },
  coachText: { fontFamily: 'Myeongjo', fontSize: 10.5, lineHeight: 14.5, color: '#2a1c0c', marginBottom: 1 },
  coachEm: { fontFamily: 'Myeongjo-ExtraBold', color: '#8e1b17' },
  coachDo: { fontFamily: 'Myeongjo-ExtraBold', fontSize: 10.5, color: '#2e6b2e', marginTop: 2 },
  coachBtn: { alignSelf: 'flex-end', marginTop: 2, paddingHorizontal: 14, paddingVertical: 4, borderRadius: 3, backgroundColor: '#8a5a20',
    borderWidth: 1, borderColor: '#2a1606', boxShadow: 'inset 0 1px 0 #ffffff40, 0 2px 4px #00000080' },
  coachBtnText: { fontFamily: 'Myeongjo-ExtraBold', fontSize: 12, color: '#fff3c4', letterSpacing: 1 },
  askTitle: { fontFamily: 'Myeongjo-ExtraBold', fontSize: 26, color: '#f3d98b', letterSpacing: 4 },
  infoWrap: { ...StyleSheet.absoluteFill, alignItems: 'center', justifyContent: 'center', backgroundColor: '#0006' },
  info: { width: 330, backgroundColor: '#efe0bd', borderWidth: 3, borderColor: '#6b4612', borderRadius: 4, padding: 16 },
  infoName: { fontFamily: 'Myeongjo-ExtraBold', fontSize: 22, color: '#2a1c0c' },
  infoTitle: { fontFamily: 'Myeongjo', fontSize: 12, color: '#5b4322', marginBottom: 8 },
  infoPower: { fontFamily: 'Myeongjo-ExtraBold', fontSize: 15, color: '#2a1c0c' },
  infoCost: { fontFamily: 'Cinzel', fontSize: 13, color: '#1f63b8' },
  infoText: { fontFamily: 'Myeongjo', fontSize: 14, lineHeight: 21, color: '#2a1c0c', marginTop: 4, padding: 8, backgroundColor: '#0001', borderLeftWidth: 3, borderLeftColor: '#6b4612' },
  infoStats: { fontFamily: 'Myeongjo-Bold', fontSize: 12, color: '#3b2a12', marginTop: 10 },
  infoHint: { fontFamily: 'Myeongjo', fontSize: 11, color: '#6b4a1d', marginTop: 6 },
});
