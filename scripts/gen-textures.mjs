// Bakes UI textures into public/ui/ (run: node scripts/gen-textures.mjs).
// Procedural, so no external assets are needed.
import sharp from 'sharp';
const OUT = new URL('../public/ui/', import.meta.url).pathname;

const svg = (w, h, body) => Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}">${body}</svg>`);

// ── dark oak table ───────────────────────────────────────────
// 2400 wide so phones wider than 16:9 can extend the table past the 1600×900 stage
// (the stage shows the centre 1600 px). The vignette is applied in CSS, not baked in.
{
  const W = 2400, H = 900;
  const body = `
  <filter id="grain" x="0" y="0" width="100%" height="100%">
    <feTurbulence type="fractalNoise" baseFrequency="0.0018 0.06" numOctaves="4" seed="3"/>
    <feColorMatrix values="0 0 0 0 .23  0 0 0 0 .13  0 0 0 0 .06  0 0 0 1.4 -.25"/>
  </filter>
  <filter id="fine" x="0" y="0" width="100%" height="100%">
    <feTurbulence type="fractalNoise" baseFrequency="0.01 0.5" numOctaves="2" seed="8"/>
    <feColorMatrix values="0 0 0 0 .08  0 0 0 0 .04  0 0 0 0 .01  0 0 0 .7 -.1"/>
  </filter>
  <filter id="knots" x="0" y="0" width="100%" height="100%">
    <feTurbulence type="turbulence" baseFrequency="0.004 0.02" numOctaves="2" seed="21"/>
    <feColorMatrix values="0 0 0 0 .1  0 0 0 0 .05  0 0 0 0 .02  0 0 0 1.6 -.9"/>
  </filter>
  <radialGradient id="v" cx="50%" cy="45%" r="75%"><stop offset="40%" stop-color="#000" stop-opacity="0"/><stop offset="100%" stop-color="#000" stop-opacity=".85"/></radialGradient>
  <linearGradient id="lamp" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ffb35a" stop-opacity=".10"/><stop offset=".5" stop-color="#ffb35a" stop-opacity="0"/></linearGradient>
  <rect width="100%" height="100%" fill="#3a2414"/>
  <rect width="100%" height="100%" filter="url(#grain)"/>
  <rect width="100%" height="100%" filter="url(#knots)"/>
  <rect width="100%" height="100%" filter="url(#fine)"/>
  ${Array.from({ length: 6 }, (_, i) => `<rect x="0" y="${i * 150}" width="${W}" height="1.5" fill="#120a04" opacity=".55"/>`).join('')}
  <rect width="100%" height="100%" fill="url(#lamp)"/>`;
  await sharp(svg(W, H, body)).jpeg({ quality: 84, mozjpeg: true }).toFile(OUT + 'table.jpg');
}

// ── parchment battle mat ─────────────────────────────────────
{
  const W = 1340, H = 420;
  const body = `
  <filter id="paper"><feTurbulence type="fractalNoise" baseFrequency="0.006" numOctaves="5" seed="5"/>
    <feColorMatrix values="0 0 0 0 .45  0 0 0 0 .31  0 0 0 0 .13  0 0 0 .55 -.02"/></filter>
  <filter id="fibre"><feTurbulence type="fractalNoise" baseFrequency="0.7" numOctaves="2" seed="2"/>
    <feColorMatrix values="0 0 0 0 .3  0 0 0 0 .2  0 0 0 0 .08  0 0 0 .22 0"/></filter>
  <filter id="stain"><feTurbulence type="fractalNoise" baseFrequency="0.02" numOctaves="3" seed="17"/>
    <feColorMatrix values="0 0 0 0 .4  0 0 0 0 .25  0 0 0 0 .08  0 0 0 1.6 -.85"/></filter>
  <radialGradient id="edge" cx="50%" cy="50%" r="62%"><stop offset="55%" stop-color="#6b4214" stop-opacity="0"/><stop offset="100%" stop-color="#4a2a0c" stop-opacity=".75"/></radialGradient>
  <rect width="100%" height="100%" fill="#ead8b0"/>
  <rect width="100%" height="100%" filter="url(#paper)"/>
  <rect width="100%" height="100%" filter="url(#stain)" opacity=".18"/>
  <rect width="100%" height="100%" filter="url(#fibre)"/>
  <rect width="100%" height="100%" fill="url(#edge)"/>`;
  await sharp(svg(W, H, body)).jpeg({ quality: 86, mozjpeg: true }).toFile(OUT + 'mat.jpg');
}

// ── tooled leather (card backs, panels) ──────────────────────
{
  const W = 300, H = 420;
  const body = `
  <filter id="lea"><feTurbulence type="fractalNoise" baseFrequency="0.09" numOctaves="4" seed="6"/>
    <feColorMatrix values="0 0 0 0 .18  0 0 0 0 .07  0 0 0 0 .03  0 0 0 .9 0"/></filter>
  <filter id="pores"><feTurbulence type="turbulence" baseFrequency="0.6" numOctaves="1" seed="4"/>
    <feColorMatrix values="0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  0 0 0 .35 0"/></filter>
  <radialGradient id="g" cx="50%" cy="45%" r="70%"><stop offset="0" stop-color="#6a2c14"/><stop offset="1" stop-color="#240c05"/></radialGradient>
  <rect width="100%" height="100%" fill="url(#g)"/>
  <rect width="100%" height="100%" filter="url(#lea)" opacity=".8"/>
  <rect width="100%" height="100%" filter="url(#pores)"/>`;
  await sharp(svg(W, H, body)).jpeg({ quality: 86, mozjpeg: true }).toFile(OUT + 'leather.jpg');
}
console.log('textures written to', OUT);
