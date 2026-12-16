import { createHash } from 'node:crypto';
import { readFileSync, readdirSync, statSync, writeFileSync } from 'node:fs';
import { join, relative, sep } from 'node:path';
import type { Plugin } from 'vite';

/** Writes dist/sw.js with a precache list of every built file and a content hash as its version. */
export function pwa(): Plugin {
  let outDir = 'dist';
  return {
    name: 'meb-pwa',
    apply: 'build',
    configResolved(c) { outDir = c.build.outDir; },
    closeBundle() {
      const files: string[] = [];
      const walk = (d: string) => {
        for (const f of readdirSync(d)) {
          const p = join(d, f);
          if (statSync(p).isDirectory()) walk(p); else files.push(relative(outDir, p).split(sep).join('/'));
        }
      };
      walk(outDir);
      const list = files.filter((f) => f !== 'sw.js' && !f.endsWith('.map')).sort();
      const hash = createHash('sha256');
      for (const f of list) hash.update(f).update(readFileSync(join(outDir, f)));
      const isArt = (f: string) => f.startsWith('art/') && f !== 'art/credits.json';
      const shell = ['./', ...list.filter((f) => !isArt(f)).map((f) => `./${f}`)];
      const art = list.filter(isArt).map((f) => `./${f}`);
      const tpl = readFileSync(new URL('./sw-template.js', import.meta.url), 'utf8');
      writeFileSync(join(outDir, 'sw.js'), tpl
        .replace('__VERSION__', hash.digest('hex').slice(0, 12))
        .replace('__SHELL__', JSON.stringify(shell))
        .replace('__ART__', JSON.stringify(art)));
    },
  };
}
