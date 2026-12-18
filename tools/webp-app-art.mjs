// Converts the captured apps/mobile/assets/ui/*.png to WebP (≈⅓ the size) and removes the PNGs.
import sharp from 'sharp';
import { readdirSync, unlinkSync } from 'node:fs';
const dir = new URL('../apps/mobile/assets/ui/', import.meta.url).pathname;
for (const f of readdirSync(dir).filter((f) => f.endsWith('.png'))) {
  await sharp(dir + f).webp({ quality: 88, alphaQuality: 95, effort: 5 }).toFile(dir + f.replace('.png', '.webp'));
  unlinkSync(dir + f);
}
console.log('done');
