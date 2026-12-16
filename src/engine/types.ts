// ───────────────────────────────────────────────────────────
//  가운데땅 전투 — core types
//  The engine is pure and deterministic (seeded RNG) so that the
//  same module can later run on an authoritative online server.
// ───────────────────────────────────────────────────────────

export type PlayerId = 0 | 1;

export type Faction = 'gondor' | 'elves' | 'mordor' | 'isengard' | 'dwarves' | 'shire' | 'neutral' | 'shadow';
export type Rarity = 'common' | 'rare' | 'epic' | 'legendary';
export type CardType = 'unit' | 'spell' | 'location';

export type Tribe =
  | 'man' | 'elf' | 'dwarf' | 'hobbit' | 'wizard' | 'orc' | 'uruk'
  | 'troll' | 'wraith' | 'beast' | 'ent' | 'spirit' | 'dragon' | 'goblin' | 'spider';

export type Keyword =
  | 'guard'    // 방패벽 — enemies must attack this first
  | 'charge'   // 돌격 — can attack immediately
  | 'rush'     // 기습 — can attack units immediately
  | 'ward'     // 가호 — ignore the first damage taken
  | 'stealth'  // 은신 — can't be targeted by the enemy until it attacks
  | 'poison';  // 모르굴 독 — destroys any unit it damages

export type TargetKind =
  | 'any' | 'enemy' | 'friendly'
  | 'anyUnit' | 'enemyUnit' | 'friendlyUnit'
  | 'enemyHero';

export interface TargetSpec {
  kind: TargetKind;
  /** If true and no legal target exists, the card may still be played. */
  optional?: boolean;
  /** Extra filter (e.g. "attack 5 or more"). */
  filter?: (u: Unit, s: GameState) => boolean;
  filterText?: string;
}

export type Ref = { kind: 'hero'; player: PlayerId } | { kind: 'unit'; uid: number };

export interface EffectCtx {
  s: GameState;
  me: PlayerId;
  /** The unit/location the effect belongs to (if any). */
  self?: Unit;
  /** Chosen target, if the card required one. */
  target?: Ref;
  /** For 유언 (deathrattle): the board index the unit occupied when it died. */
  pos?: number;
  /** Card definition id. */
  cardId: string;
}

export type Effect = (ctx: EffectCtx) => void;

export interface CardDef {
  id: string;
  name: string;
  /** Small subtitle (e.g. 'the Grey'). */
  title?: string;
  type: CardType;
  cost: number;
  attack?: number;
  health?: number;
  faction: Faction;
  rarity: Rarity;
  tribe?: Tribe;
  keywords?: Keyword[];
  text: string;
  flavor?: string;
  art: string;
  /** Focus point for art cropping, CSS object-position. */
  artPos?: string;
  token?: boolean;
  /** Not collectible / story only. */
  story?: boolean;

  target?: TargetSpec;
  /** 등장 (battlecry) for units, main effect for spells, on-play for locations. */
  onPlay?: Effect;
  /** 유언 (deathrattle). */
  onDeath?: Effect;
  onTurnEnd?: Effect;
  onTurnStart?: Effect;
  /** After this unit survives damage. */
  onDamaged?: Effect;
  /** Locations: duration in owner turns. */
  duration?: number;
  /** Spells that return to hand after being cast (e.g. the One Ring). */
  returnsToHand?: boolean;
  /** 대열: the effect depends on where the unit is placed, so every board position is a distinct play. */
  positional?: boolean;
  /** AI hint: how much the AI likes to play this. */
  aiBias?: number;
}

export interface HeroDef {
  id: string;
  name: string;
  title: string;
  faction: Faction;
  hp: number;
  art: string;
  artPos?: string;
  power: {
    name: string;
    text: string;
    cost: number;
    target?: TargetSpec;
    effect: Effect;
  };
}

export interface Unit {
  uid: number;
  cardId: string;
  owner: PlayerId;
  atk: number;
  hp: number;
  maxHp: number;
  keywords: Keyword[];
  /** Summoned this turn. */
  sleeping: boolean;
  attacksMade: number;
  stunned: boolean;
  /** Number of buffs (for visual sparkle only). */
  buffed?: boolean;
}

export interface HandCard {
  uid: number;
  cardId: string;
  /** Cost modifier (e.g. discounts). */
  costMod?: number;
}

export interface Hero {
  heroId: string;
  hp: number;
  maxHp: number;
  armor: number;
  powerUsed: boolean;
}

export interface LocationState {
  uid: number;
  cardId: string;
  turnsLeft: number;
}

export interface PlayerState {
  id: PlayerId;
  hero: Hero;
  deck: HandCard[];
  hand: HandCard[];
  board: Unit[];
  hope: number;
  maxHope: number;
  /** 타락 (corruption) 0..10. */
  corruption: number;
  location: LocationState | null;
  fatigue: number;
  cardsPlayedThisTurn: number;
}

export interface StoryRules {
  /** Player (0) wins after surviving this many of their own turns. */
  surviveTurns?: number;
  surviveText?: string;
  /** Message shown when survive condition triggers. */
  surviveWinText?: string;
  /** Called at the start of every turn (scripted events). */
  onTurnStart?: (s: GameState, events: GameEvent[]) => void;
}

export interface GameState {
  players: [PlayerState, PlayerState];
  active: PlayerId;
  turn: number;
  rng: number;
  nextUid: number;
  winner: PlayerId | 'draw' | null;
  /** Story mode rules (functions are fine: state is cloned structurally per event). */
  storyId?: string;
  /** Count of turns each player has started. */
  turnsTaken: [number, number];
}

export type GameEvent =
  | { t: 'start'; first: PlayerId }
  | { t: 'turn'; player: PlayerId }
  | { t: 'draw'; player: PlayerId; uid: number; burned?: boolean }
  | { t: 'fatigue'; player: PlayerId; amount: number }
  | { t: 'play'; player: PlayerId; uid: number; cardId: string; target?: Ref }
  | { t: 'summon'; player: PlayerId; uid: number; cardId: string }
  | { t: 'attack'; src: Ref; dst: Ref }
  | { t: 'damage'; target: Ref; amount: number; source?: Ref; blocked?: boolean }
  | { t: 'heal'; target: Ref; amount: number }
  | { t: 'armor'; player: PlayerId; amount: number }
  | { t: 'buff'; uid: number; atk: number; hp: number }
  | { t: 'keyword'; uid: number; kw: Keyword }
  | { t: 'stun'; uid: number }
  | { t: 'death'; uid: number; cardId: string; player: PlayerId }
  | { t: 'bounce'; uid: number; player: PlayerId }
  | { t: 'steal'; uid: number; from: PlayerId }
  | { t: 'discard'; player: PlayerId; cardId: string }
  | { t: 'corruption'; player: PlayerId; amount: number; total: number }
  | { t: 'corrupted'; player: PlayerId }
  | { t: 'location'; player: PlayerId; cardId: string }
  | { t: 'locationEnd'; player: PlayerId; cardId: string }
  | { t: 'trigger'; uid: number }
  | { t: 'power'; player: PlayerId; target?: Ref }
  | { t: 'projectile'; from: Ref | null; to: Ref; style: 'arrow' | 'fire' | 'shadow' | 'light' }
  | { t: 'aoe'; player: PlayerId; style: 'fire' | 'flood' | 'shadow' | 'light' | 'quake' }
  | { t: 'banner'; text: string; sub?: string }
  | { t: 'gameover'; winner: PlayerId | 'draw'; reason?: string };

export interface StampedEvent {
  ev: GameEvent;
  /** Full state snapshot right after the event. */
  after: GameState;
}

export type Action =
  | { type: 'play'; uid: number; target?: Ref; pos?: number }
  | { type: 'attack'; attacker: number; target: Ref }
  | { type: 'power'; target?: Ref }
  | { type: 'end' };
