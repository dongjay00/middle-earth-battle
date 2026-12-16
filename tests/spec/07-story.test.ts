import { describe, it, expect } from 'vitest';
import { arena, endTurn, passRound, ids, createGame, card } from '../helpers';
import { CHAPTERS } from '../../src/story/chapters';
import { HEROES } from '../../src/engine/ops';

const story = (id: string) => { const s = arena(); s.storyId = id; return s; };
const rounds = (s: ReturnType<typeof arena>, n: number) => { for (let i = 0; i < n && s.winner === null; i++) passRound(s); };

describe('스토리 데이터', () => {
  it('15개 장이 『호빗』 5장, 『반지의 제왕』 10장 순서로 번호가 매겨져 있다', () => {
    expect(CHAPTERS.map((c) => c.num)).toEqual(Array.from({ length: 15 }, (_, i) => i + 1));
    expect(CHAPTERS.filter((c) => c.book === '호빗')).toHaveLength(5);
    expect(CHAPTERS.filter((c) => c.book === '반지의 제왕')).toHaveLength(10);
    expect(CHAPTERS.findIndex((c) => c.book === '반지의 제왕')).toBe(5);
  });

  for (const ch of CHAPTERS) {
    it(`제${ch.num}장 「${ch.title}」 — 영웅·카드가 모두 정의되어 있고 대사가 있다`, () => {
      ch.setup.heroes.forEach((h) => expect(HEROES[h], h).toBeTruthy());
      ch.setup.decks.flat().forEach((c) => expect(() => card(c)).not.toThrow());
      expect(ch.intro.length).toBeGreaterThan(0);
      expect(ch.outro.length).toBeGreaterThan(0);
      expect(['easy', 'normal', 'hard']).toContain(ch.ai);
      const { state } = createGame({ ...ch.setup, storyId: ch.id, seed: 1, first: 0 });
      expect(state.winner).toBeNull();
    });
  }
});

describe('버티기 승리 조건', () => {
  const survive: [string, number][] = [['trolls', 6], ['barrow', 6], ['weathertop', 7], ['moria', 6], ['amon_hen', 7], ['helm', 9], ['shelob_lair', 7], ['blackgate', 10], ['mount_doom', 8]];
  for (const [id, n] of survive) {
    it(`${id}: 플레이어가 ${n}번의 턴을 버티고 다음 턴이 시작되면 승리한다`, () => {
      const s = story(id);
      s.turnsTaken = [1, 0];
      rounds(s, n - 1);
      expect(s.winner).toBeNull();
      passRound(s);
      expect(s.winner).toBe(0);
    });
  }

  it('버티기 조건이 없는 장(고블린·스마우그·펠렌노르)은 시간이 지나도 끝나지 않는다', () => {
    for (const id of ['goblins', 'spiders', 'smaug', 'five_armies', 'isengard_fall', 'pelennor']) {
      const s = story(id);
      s.players.forEach((p) => { p.deck = Array.from({ length: 40 }, (_, i) => ({ uid: 50000 + i + p.id * 100, cardId: 'easterling' })); });
      rounds(s, 12);
      expect(s.winner, id).toBeNull();
    }
  });
});

describe('스크립트 이벤트', () => {
  it('안개산맥 아래: 적의 3번째 턴마다 고블린 둘이 나타난다', () => {
    const s = story('goblins');
    endTurn(s); endTurn(s); endTurn(s); endTurn(s); // 적 턴 1, 2
    expect(ids(s, 1)).toEqual([]);
    endTurn(s); // 적 턴 3
    expect(ids(s, 1)).toEqual(['goblin', 'goblin']);
  });

  it('바람마루: 적 턴이 시작될 때마다 플레이어의 타락이 1 오른다', () => {
    const s = story('weathertop');
    endTurn(s);
    expect(s.players[0].corruption).toBe(1);
    endTurn(s); endTurn(s);
    expect(s.players[0].corruption).toBe(2);
  });

  it('크하잣둠의 다리: 적의 3번째 턴마다 모리아 오크가 나타난다', () => {
    const s = story('moria');
    endTurn(s); endTurn(s); endTurn(s); endTurn(s); endTurn(s);
    expect(ids(s, 1)).toEqual(['moria_orc']);
  });

  it('펠렌노르 평원: 플레이어의 4번째 턴에 로한 기병 둘이 합류한다', () => {
    const s = story('pelennor');
    s.turnsTaken = [1, 0];
    rounds(s, 2);
    expect(ids(s, 0)).toEqual([]);
    passRound(s);
    expect(ids(s, 0)).toEqual(['rohan_rider_token', 'rohan_rider_token']);
  });

  it('검은 문: 적 턴마다 오크가 나오고, 플레이어의 6번째 턴에 독수리 둘이 온다', () => {
    const s = story('blackgate');
    s.turnsTaken = [1, 0];
    endTurn(s);
    expect(ids(s, 1)).toEqual(['orc_grunt']);
    endTurn(s);
    rounds(s, 4);
    expect(ids(s, 0)).toEqual(['eagle', 'eagle']);
  });
});
