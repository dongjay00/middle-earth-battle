// Deck-building rules shared by the deck builder, the versus screen and the tests.
import { CARDS } from './ops';
import type { CardDef } from './types';
import type { DeckDef } from './decks';

export const DECK_SIZE = 30;
export const maxCopies = (c: CardDef) => (c.rarity === 'legendary' ? 1 : 2);
/** Cards a faction may put in a deck: its own collectible cards plus neutral ones. */
export const poolFor = (f: DeckDef['faction']) =>
  Object.values(CARDS).filter((c) => !c.token && !c.story && (c.faction === f || c.faction === 'neutral'))
    .sort((a, b) => a.cost - b.cost || (a.faction === 'neutral' ? 1 : 0) - (b.faction === 'neutral' ? 1 : 0) || a.name.localeCompare(b.name));
export function deckProblems(d: { faction: DeckDef['faction']; cards: string[] }): string[] {
  const out: string[] = [];
  if (d.cards.length !== DECK_SIZE) out.push(`${DECK_SIZE}장이어야 합니다 (현재 ${d.cards.length}장)`);
  const counts = new Map<string, number>();
  d.cards.forEach((c) => counts.set(c, (counts.get(c) ?? 0) + 1));
  for (const [id, n] of counts) {
    const c = CARDS[id];
    if (!c) { out.push(`알 수 없는 카드: ${id}`); continue; }
    if (n > maxCopies(c)) out.push(`${c.name}은(는) ${maxCopies(c)}장까지만 넣을 수 있습니다`);
    if (c.faction !== d.faction && c.faction !== 'neutral') out.push(`${c.name}은(는) 이 진영에 넣을 수 없습니다`);
  }
  return out;
}

