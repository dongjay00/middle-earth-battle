// The game rules live in the @meb/core workspace package (packages/core), shared with the web app. Importing the card/story modules registers every
// card, hero and chapter; nothing here is a copy.
import '@meb/core/engine/cards';
import '@meb/core/engine/cards2';
import '@meb/core/engine/cards3';
import '@meb/core/story/chapters';

export {
  createGame, applyAction, canPlay, needsTarget, canAttack, attackTargets, validTargets, canUsePower,
  costOf, sameRef, card, hero, legalActions,
} from '@meb/core/engine/engine';
export { chooseAction } from '@meb/core/ai/ai';
export type { Setup } from '@meb/core/engine/engine';
export type { Difficulty } from '@meb/core/ai/ai';
export { DECKS } from '@meb/core/engine/decks';
export type { DeckDef } from '@meb/core/engine/decks';
export { findUnit, MAX_BOARD, CORRUPTION_MAX } from '@meb/core/engine/ops';
export type {
  Action, CardDef, Faction, GameEvent, GameState, PlayerId, Ref, StampedEvent, Unit, Keyword, Rarity, CardType,
} from '@meb/core/engine/types';

import { CARDS, HEROES } from '@meb/core/engine/ops';
export { CARDS, HEROES };
export { CHAPTERS } from '@meb/core/story/chapters';
export type { Chapter, Line } from '@meb/core/story/chapters';
export { DECK_SIZE, maxCopies, poolFor, deckProblems } from '@meb/core/engine/deckrules';
export { STORY_RULES } from '@meb/core/engine/engine';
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
