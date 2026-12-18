// The game rules are shared with the web version (../src). Importing the card/story modules registers every
// card, hero and chapter; nothing here is a copy.
import '../../../src/engine/cards';
import '../../../src/engine/cards2';
import '../../../src/engine/cards3';
import '../../../src/story/chapters';

export {
  createGame, applyAction, canPlay, needsTarget, canAttack, attackTargets, validTargets, canUsePower,
  costOf, sameRef, card, hero, legalActions,
} from '../../../src/engine/engine';
export { chooseAction } from '../../../src/ai/ai';
export type { Setup } from '../../../src/engine/engine';
export type { Difficulty } from '../../../src/ai/ai';
export { DECKS } from '../../../src/engine/decks';
export type { DeckDef } from '../../../src/engine/decks';
export { findUnit, MAX_BOARD, CORRUPTION_MAX } from '../../../src/engine/ops';
export type {
  Action, CardDef, Faction, GameEvent, GameState, PlayerId, Ref, StampedEvent, Unit, Keyword, Rarity, CardType,
} from '../../../src/engine/types';

import { CARDS, HEROES } from '../../../src/engine/ops';
export { CARDS, HEROES };
export { CHAPTERS } from '../../../src/story/chapters';
export type { Chapter, Line } from '../../../src/story/chapters';
export { DECK_SIZE, maxCopies, poolFor, deckProblems } from '../../../src/engine/deckrules';
export { STORY_RULES } from '../../../src/engine/engine';
import credits from '../../assets/art/credits.json';

export const artKeyOfCard = (cardId: string) => CARDS[cardId]?.art ?? cardId;
export const artKeyOfHero = (heroId: string) => HEROES[heroId]?.art ?? 'hero_' + heroId;
/** Engravings and line art are multiplied into the parchment; colour paintings keep their colour. */
export const isMono = (key: string) => !!(credits as Record<string, { mono?: boolean }>)[key]?.mono;

export const TRIBE_NAME: Record<string, string> = {
  man: '인간', elf: '요정', dwarf: '난쟁이', hobbit: '호빗', wizard: '마법사', orc: '오크', uruk: '우루크하이',
  troll: '트롤', wraith: '망령', beast: '야수', ent: '엔트', spirit: '혼령', dragon: '용', goblin: '고블린', spider: '거미',
};
export const TYPE_NAME = { unit: '하수인', spell: '주문', location: '지형' } as const;
export const FACTION_NAME: Record<string, string> = {
  gondor: '곤도르 · 로한', elves: '요정', mordor: '모르도르', isengard: '아이센가드', dwarves: '에레보르', shire: '샤이어', neutral: '중립', shadow: '어둠',
};
export const KEYWORDS = ['방패벽', '돌격', '기습', '가호', '은신', '모르굴 독', '등장:', '유언:', '지형', '타락', '발굴', '대열'];
