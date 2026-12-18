import { it, expect } from 'vitest';
import fs from 'node:fs';
import '@meb/core/engine/cards'; import '@meb/core/engine/cards2'; import '@meb/core/engine/cards3';
import { CARDS, HEROES } from '@meb/core/engine/ops';
import { CHAPTERS } from '@meb/core/story/chapters';
it('모든 카드·영웅·장의 그림 파일이 있다', () => {
  const keys = new Set([...Object.values(CARDS).map((c) => c.art), ...Object.values(HEROES).map((h) => h.art), ...CHAPTERS.map((c) => c.art)]);
  const missing = [...keys].filter((k) => !fs.existsSync(`${__dirname}/../public/art/${k}.jpg`));
  expect(missing).toEqual([]);
});
