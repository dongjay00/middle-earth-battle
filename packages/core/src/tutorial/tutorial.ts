// ───────────────────────────────────────────────────────────
//  튜토리얼 — a scripted first battle that teaches the rules.
//
//  The game itself is an ordinary engine game. What makes it a lesson:
//  • fixed decks drawn in order (no shuffle) and a scripted opponent,
//    so every step below always finds the board it expects;
//  • a list of steps, each either "read and tap 다음" or "do exactly this",
//    and the UI only lets through actions the current step allows;
//  • the last step is free play against an easy AI, to finish the foe off.
//  Web and mobile share this file; they only draw the coach and the highlight.
// ───────────────────────────────────────────────────────────
import type { Action, GameState, PlayerId } from '../engine/types';
import type { Setup } from '../engine/engine';
import { canAttack, legalActions } from '../engine/engine';
import { card, findUnit } from '../engine/ops';
import { chooseAction } from '../ai/ai';

export const TUTORIAL_ID = 'tutorial';
export const TUTORIAL_TITLE = '튜토리얼 · 고블린 소굴의 훈련';
export const TUTORIAL_GOAL = '안내를 따라 고블린 대왕을 쓰러뜨리세요.';

const ME: PlayerId = 0;
const FOE: PlayerId = 1;

export const TUTORIAL_SETUP: Setup = {
  heroes: ['aragorn', 'great_goblin'],
  decks: [
    // drawn top first: 3 in the opening hand, then one at the start of each turn
    ['gondor_soldier', 'wall_archer', 'elbereth', 'rohan_rider', 'lembas', 'shield_wall', 'athelas',
      'tower_guard', 'eagle', 'swan_knight', 'beacons', 'ithilien_ranger', 'eomer', 'boromir', 'gondor_soldier',
      'wall_archer', 'rohan_rider', 'tower_guard', 'lembas', 'athelas'],
    ['goblin', 'morannon_guard', 'haradrim_archer', 'goblin', 'mordor_orc', 'goblin', 'mordor_orc', 'goblin',
      'mordor_orc', 'goblin', 'mordor_orc', 'goblin', 'mordor_orc', 'goblin', 'mordor_orc', 'goblin'],
  ],
  first: 0,
  seed: 20261227,
  noShuffle: true,
  heroHp: [30, 12],
  storyId: TUTORIAL_ID,
};

/** What the coach points at. The UI maps it to its own layout. */
export type Focus =
  | { k: 'hero'; p: PlayerId }
  | { k: 'hope'; p: PlayerId }
  | { k: 'power'; p: PlayerId }
  | { k: 'deck'; p: PlayerId }
  | { k: 'row'; p: PlayerId }
  | { k: 'unit'; p: PlayerId; cardId: string }
  | { k: 'hand' }
  | { k: 'handCard'; cardId: string }
  | { k: 'end' };

export type Wait =
  | { k: 'tap' }
  | { k: 'free' }
  | {
    k: 'act';
    allow: (a: Action, s: GameState) => boolean;
    /** Checked after an allowed action; default: the step is done. */
    done?: (s: GameState) => boolean;
  };

export interface TutorialStep {
  id: string;
  title: string;
  /** Short paragraphs. «…» marks a word to emphasise. */
  text: string;
  focus?: Focus;
  wait: Wait;
  /** Shown when the player tries something the step does not allow. */
  hint?: string;
}

const playOf = (s: GameState, a: Action) =>
  a.type === 'play' ? s.players[ME].hand.find((h) => h.uid === a.uid)?.cardId : undefined;
const unitCard = (s: GameState, uid: number) => findUnit(s, uid)?.cardId;
const isFoeHero = (r: { kind: string; player?: PlayerId } | undefined) => r?.kind === 'hero' && r.player === FOE;
const noAttacksLeft = (s: GameState) => !s.players[ME].board.some((u) => canAttack(s, u));

export const TUTORIAL_STEPS: TutorialStep[] = [
  // ── 1턴 ──────────────────────────────────────────────
  {
    id: 'welcome', title: '가운데땅 전투에 오신 것을 환영합니다',
    text: '이 전투에서는 영웅이 맞붙습니다. 위쪽의 «고블린 대왕»이 상대입니다.\n상대 영웅의 체력을 0으로 만들면 승리합니다.',
    focus: { k: 'hero', p: FOE }, wait: { k: 'tap' },
  },
  {
    id: 'my-hero', title: '나의 영웅',
    text: '아래쪽이 당신의 영웅 «아라곤»입니다. 오른쪽 아래 숫자가 체력입니다.\n체력이 0이 되면 패배합니다.',
    focus: { k: 'hero', p: ME }, wait: { k: 'tap' },
  },
  {
    id: 'hope', title: '희망',
    text: '카드를 내려면 «희망»을 씁니다. 매 턴 시작마다 희망이 최대치까지 차오르고, 최대치는 턴마다 1씩 늘어납니다(최대 10).\n지금은 희망이 1개입니다.',
    focus: { k: 'hope', p: ME }, wait: { k: 'tap' },
  },
  {
    id: 'hand', title: '손패',
    text: '아래의 카드들이 손패입니다. 카드 왼쪽 위 보석의 숫자가 «비용», 아래 두 숫자가 «공격력»과 «체력»입니다.\n카드를 누르면 크게 볼 수 있습니다.',
    focus: { k: 'hand' }, wait: { k: 'tap' },
  },
  {
    id: 'play-soldier', title: '하수인 내기',
    text: '비용 1인 «곤도르 보병»을 끌어서 전장에 내려놓으세요.',
    focus: { k: 'handCard', cardId: 'gondor_soldier' },
    wait: { k: 'act', allow: (a, s) => playOf(s, a) === 'gondor_soldier' },
    hint: '곤도르 보병을 전장으로 끌어다 놓으세요',
  },
  {
    id: 'sleep', title: '갓 나온 하수인은 잠듭니다',
    text: '전장에 나온 하수인은 «다음 턴부터» 공격할 수 있습니다.\n곤도르 보병은 «방패벽»을 가졌습니다. 상대는 방패벽 하수인부터 공격해야 합니다.',
    focus: { k: 'unit', p: ME, cardId: 'gondor_soldier' }, wait: { k: 'tap' },
  },
  {
    id: 'end-1', title: '턴 종료',
    text: '이번 턴에 할 수 있는 일을 마쳤습니다. «턴 종료»를 눌러 상대에게 차례를 넘기세요.',
    focus: { k: 'end' }, wait: { k: 'act', allow: (a) => a.type === 'end' },
    hint: '턴 종료 버튼을 누르세요',
  },
  // ── 2턴 ──────────────────────────────────────────────
  {
    id: 'foe-played', title: '상대의 하수인',
    text: '상대가 «고블린»을 냈습니다. 새 턴이 되어 희망이 2개로 늘었고, 카드를 1장 뽑았습니다.',
    focus: { k: 'unit', p: FOE, cardId: 'goblin' }, wait: { k: 'tap' },
  },
  {
    id: 'attack', title: '공격',
    text: '이제 곤도르 보병이 공격할 수 있습니다. 보병을 끌어 «고블린»에게 놓으세요.\n공격하면 두 하수인이 서로의 공격력만큼 피해를 주고받습니다.',
    focus: { k: 'unit', p: ME, cardId: 'gondor_soldier' },
    wait: { k: 'act', allow: (a, s) => a.type === 'attack' && a.target.kind === 'unit' && unitCard(s, a.target.uid) === 'goblin' },
    hint: '곤도르 보병을 끌어 고블린에게 놓으세요',
  },
  {
    id: 'battlecry', title: '등장 효과',
    text: '고블린이 쓰러졌습니다! 보병은 피해를 1 입었습니다.\n이번엔 «성벽 궁수»를 내세요. 내려놓으면 «등장» 효과로 1의 피해를 줄 대상을 고릅니다. 상대 영웅을 노리세요.',
    focus: { k: 'handCard', cardId: 'wall_archer' },
    wait: { k: 'act', allow: (a, s) => playOf(s, a) === 'wall_archer' && isFoeHero(a.type === 'play' ? a.target : undefined) },
    hint: '성벽 궁수를 내고, 화살로 고블린 대왕을 노리세요',
  },
  {
    id: 'end-2', title: '턴 종료',
    text: '희망을 모두 썼습니다. 턴을 넘기세요.',
    focus: { k: 'end' }, wait: { k: 'act', allow: (a) => a.type === 'end' },
    hint: '턴 종료 버튼을 누르세요',
  },
  // ── 3턴 ──────────────────────────────────────────────
  {
    id: 'guard', title: '방패벽',
    text: '상대가 «모란논 경비대»를 냈습니다. 방패벽이 있는 동안에는 다른 하수인도, 영웅도 공격할 수 없습니다.\n방패벽을 먼저 무너뜨려야 합니다.',
    focus: { k: 'unit', p: FOE, cardId: 'morannon_guard' }, wait: { k: 'tap' },
  },
  {
    id: 'spell', title: '주문',
    text: '주문은 전장에 남지 않고 효과만 냅니다. «엘베레스여!»를 끌어 올린 뒤 «모란논 경비대»를 고르세요. 3의 피해로 쓰러뜨립니다.',
    focus: { k: 'handCard', cardId: 'elbereth' },
    wait: {
      k: 'act',
      allow: (a, s) => playOf(s, a) === 'elbereth' && a.type === 'play' && a.target?.kind === 'unit' && unitCard(s, a.target.uid) === 'morannon_guard',
    },
    hint: '엘베레스여!로 모란논 경비대를 노리세요',
  },
  {
    id: 'face', title: '영웅 공격',
    text: '길이 열렸습니다! 보병과 궁수로 «고블린 대왕»을 직접 공격하세요.',
    focus: { k: 'hero', p: FOE },
    wait: { k: 'act', allow: (a) => a.type === 'attack' && isFoeHero(a.target), done: noAttacksLeft },
    hint: '하수인을 끌어 고블린 대왕에게 놓으세요',
  },
  {
    id: 'end-3', title: '턴 종료',
    text: '좋습니다. 남은 희망 1개로 낼 카드가 없으니 턴을 넘기세요.',
    focus: { k: 'end' }, wait: { k: 'act', allow: (a) => a.type === 'end' },
    hint: '턴 종료 버튼을 누르세요',
  },
  // ── 4턴 ──────────────────────────────────────────────
  {
    id: 'charge', title: '돌격',
    text: '상대 궁수가 아라곤에게 화살을 쏘았습니다.\n«로한 기병»은 «돌격» 하수인이라 나온 턴에 바로 공격할 수 있습니다. 내세요.',
    focus: { k: 'handCard', cardId: 'rohan_rider' },
    wait: { k: 'act', allow: (a, s) => playOf(s, a) === 'rohan_rider' },
    hint: '로한 기병을 전장에 내려놓으세요',
  },
  {
    id: 'attack-free', title: '공격 대상 고르기',
    text: '모든 하수인으로 공격하세요. 상대 하수인을 처치해도 되고, 영웅을 노려도 됩니다.\n하수인을 남겨두면 다음 턴에 그 하수인이 공격해 옵니다.',
    focus: { k: 'row', p: ME },
    wait: { k: 'act', allow: (a) => a.type === 'attack', done: noAttacksLeft },
    hint: '하수인을 끌어 공격하세요',
  },
  {
    id: 'end-4', title: '턴 종료',
    text: '남은 희망 1개로는 «렘바스»를 낼 수도 있습니다. 원하는 대로 하고 턴을 넘기세요.',
    focus: { k: 'end' },
    wait: { k: 'act', allow: (a, s) => a.type === 'end' || (a.type === 'play' && playOf(s, a) === 'lembas') , done: (s) => s.active !== ME },
    hint: '렘바스를 쓰거나 턴을 넘기세요',
  },
  // ── 5턴 ──────────────────────────────────────────────
  {
    id: 'power', title: '영웅 능력',
    text: '영웅마다 한 턴에 한 번 쓸 수 있는 «영웅 능력»이 있습니다. 아라곤의 «왕의 손길»은 희망 2로 체력을 2 회복합니다.\n능력을 누른 뒤 아라곤을 고르세요.',
    focus: { k: 'power', p: ME },
    wait: { k: 'act', allow: (a) => a.type === 'power' },
    hint: '영웅 능력을 누르세요',
  },
  {
    id: 'corruption', title: '타락',
    text: '일부 강력한 카드는 영웅에게 «타락»을 쌓습니다. 영웅 둘레의 붉은 고리가 타락입니다.\n타락이 10이 되면 영웅이 8의 피해를 받습니다. 힘에는 대가가 따릅니다.',
    focus: { k: 'hero', p: ME }, wait: { k: 'tap' },
  },
  {
    id: 'finish', title: '마무리',
    text: '이제 자유롭게 싸워 고블린 대왕을 쓰러뜨리세요!\n할 일을 마치면 턴 종료를 누르는 것을 잊지 마세요.',
    focus: { k: 'hero', p: FOE }, wait: { k: 'free' },
  },
];

/** May the player take this action now? */
export function tutorialAllows(step: TutorialStep | undefined, a: Action, s: GameState): boolean {
  if (!step) return true;
  if (step.wait.k === 'free') return true;
  if (step.wait.k === 'tap') return false;
  return step.wait.allow(a, s);
}

/** After an allowed action, is the step finished? `after` is the state once the action resolved. */
export function tutorialStepDone(step: TutorialStep | undefined, after: GameState): boolean {
  if (!step || step.wait.k !== 'act') return false;
  return step.wait.done ? step.wait.done(after) : true;
}

/** Is there any allowed action matching `pred` (e.g. "this hand card", "this unit")? */
export function tutorialCan(step: TutorialStep | undefined, s: GameState, pred: (a: Action) => boolean): boolean {
  return legalActions(s).some((a) => pred(a) && tutorialAllows(step, a, s));
}

/** The scripted opponent: a fixed plan for its first three turns, then an easy AI. */
const FOE_PLAN: Record<number, { play: string; target?: 'hero' }[]> = {
  1: [{ play: 'goblin' }],
  2: [{ play: 'morannon_guard' }],
  3: [{ play: 'haradrim_archer', target: 'hero' }],
};

export function tutorialFoeAction(s: GameState): Action {
  const turn = s.turnsTaken[FOE];
  const plan = FOE_PLAN[turn];
  if (!plan) return chooseAction(s, 'easy');
  const pl = s.players[FOE];
  for (const step of plan) {
    const hc = pl.hand.find((h) => h.cardId === step.play);
    if (!hc) continue;
    const a: Action = step.target === 'hero'
      ? { type: 'play', uid: hc.uid, target: { kind: 'hero', player: ME } }
      : { type: 'play', uid: hc.uid };
    if (legalActions(s).some((x) => x.type === 'play' && x.uid === hc.uid)) return a;
  }
  return { type: 'end' };
}

/** Name of a card in the step's focus, for UIs that want it. */
export const focusName = (f?: Focus) => (f && (f.k === 'unit' || f.k === 'handCard') ? card(f.cardId).name : undefined);
