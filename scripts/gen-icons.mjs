// Builds the favicon and the PWA / home-screen icons from one SVG design.
// usage: node scripts/gen-icons.mjs
import sharp from 'sharp';
import { writeFileSync } from 'node:fs';

/** The ring + star motif, drawn in a 64×64 box. */
const motif = `
  <!-- cast shadow of the ring on the leather -->
  <ellipse cx="33" cy="38.5" rx="20" ry="16.5" fill="none" stroke="#000" stroke-opacity=".55" stroke-width="9" filter="url(#soft)"/>
  <!-- ring body: dark rim, then a vertical gold gradient so the top catches light and the underside falls away -->
  <ellipse cx="32" cy="35" rx="19" ry="16" fill="none" stroke="#1a0c02" stroke-width="10.5"/>
  <ellipse cx="32" cy="35" rx="19" ry="16" fill="none" stroke="url(#ringBody)" stroke-width="8"/>
  <!-- inner and outer bevel edges -->
  <ellipse cx="32" cy="35" rx="22.6" ry="19.6" fill="none" stroke="url(#edgeOut)" stroke-width="1.1"/>
  <ellipse cx="32" cy="35" rx="15.4" ry="12.4" fill="none" stroke="url(#edgeIn)" stroke-width="1.1"/>
  <!-- glowing inscription on the band -->
  <ellipse cx="32" cy="35" rx="19" ry="16" fill="none" stroke="#ff7a1a" stroke-width="1.1" stroke-dasharray="2.2 1.3 .8 1.6"
    stroke-opacity=".75" filter="url(#glow)" clip-path="url(#lowerBand)"/>
  <!-- specular highlight along the top-left of the band -->
  <path d="M15.2 30.5A18.5 15.2 0 0 1 30 19.4" fill="none" stroke="#fffbe6" stroke-width="2.2" stroke-linecap="round" opacity=".9" filter="url(#tiny)"/>
  <path d="M44 22.8A18.5 15.2 0 0 1 49.6 29" fill="none" stroke="#fffbe6" stroke-width="1.2" stroke-linecap="round" opacity=".55"/>
  <!-- star: faceted, with its own shadow -->
  <g filter="url(#starShadow)">
    <path d="M32 3.5L35 12.2L44 12.4L36.9 17.8L39.5 26.4L32 21.2L24.5 26.4L27.1 17.8L20 12.4L29 12.2Z" fill="url(#starGold)" stroke="#2a1504" stroke-width="1.1" stroke-linejoin="round"/>
    <path d="M32 3.5L32 21.2L24.5 26.4L27.1 17.8L20 12.4L29 12.2Z" fill="#fff" opacity=".28"/>
    <path d="M32 21.2L39.5 26.4L36.9 17.8L44 12.4L35 12.2L32 3.5Z" fill="#000" opacity=".12"/>
  </g>`;

const defs = `
  <defs>
    <radialGradient id="leather" cx="42%" cy="34%" r="78%">
      <stop offset="0" stop-color="#6b4220"/><stop offset=".55" stop-color="#3a220e"/><stop offset="1" stop-color="#160b03"/>
    </radialGradient>
    <linearGradient id="ringBody" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#fff3c0"/><stop offset=".22" stop-color="#f0c75a"/><stop offset=".5" stop-color="#b9862a"/>
      <stop offset=".72" stop-color="#e0aa40"/><stop offset="1" stop-color="#5c3608"/>
    </linearGradient>
    <linearGradient id="edgeOut" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff6d0"/><stop offset=".5" stop-color="#a07020"/><stop offset="1" stop-color="#2a1504"/></linearGradient>
    <linearGradient id="edgeIn" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#2a1504"/><stop offset=".55" stop-color="#8a5a14"/><stop offset="1" stop-color="#ffe9a8"/></linearGradient>
    <linearGradient id="starGold" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#fffbe0"/><stop offset=".5" stop-color="#f1cd6a"/><stop offset="1" stop-color="#a8741c"/></linearGradient>
    <linearGradient id="rim" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#f3d98b"/><stop offset=".5" stop-color="#9a6a22"/><stop offset="1" stop-color="#4a2c08"/></linearGradient>
    <filter id="soft" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="2"/></filter>
    <filter id="tiny"><feGaussianBlur stdDeviation=".35"/></filter>
    <filter id="glow" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation=".6" result="b"/><feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge></filter>
    <filter id="starShadow" x="-30%" y="-30%" width="160%" height="170%"><feDropShadow dx=".6" dy="1.6" stdDeviation="1.1" flood-color="#000" flood-opacity=".7"/></filter>
    <filter id="grain"><feTurbulence type="fractalNoise" baseFrequency="1.4" numOctaves="2" seed="7"/>
      <feColorMatrix values="0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  0 0 0 .22 0"/><feComposite in2="SourceGraphic" operator="in"/></filter>
    <clipPath id="lowerBand"><rect x="0" y="36" width="64" height="30"/></clipPath>
  </defs>`;

/** Rounded tile (favicon / iOS / "any" icon): embossed leather with a gold rim. */
const tile = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">${defs}
  <rect x="1" y="1.6" width="62" height="62" rx="14" fill="#000" opacity=".35"/>
  <rect x="1" y="1" width="62" height="62" rx="14" fill="url(#leather)"/>
  <rect x="1" y="1" width="62" height="62" rx="14" fill="#fff" filter="url(#grain)"/>
  <rect x="1.8" y="1.8" width="60.4" height="60.4" rx="13.2" fill="none" stroke="url(#rim)" stroke-width="1.6"/>
  <rect x="4" y="4" width="56" height="56" rx="11" fill="none" stroke="#000" stroke-opacity=".45" stroke-width="1"/>
  <rect x="4.8" y="4.8" width="54.4" height="54.4" rx="10.4" fill="none" stroke="#f3d98b" stroke-opacity=".18" stroke-width=".6"/>
  ${motif}
</svg>`;

/** Full-bleed square: Android adaptive (maskable) icons keep the motif inside the 80% safe zone; iOS rounds the
 *  corners itself and crops nothing, so it can carry a larger motif. */
const square = (k) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">${defs}
  <rect width="64" height="64" fill="url(#leather)"/>
  <rect width="64" height="64" fill="#fff" filter="url(#grain)"/>
  <g transform="translate(32 33) scale(${k}) translate(-32 -33)">${motif}</g>
</svg>`;
const maskable = square(.66);

writeFileSync('public/favicon.svg', tile);
const png = (src, size, out) => sharp(Buffer.from(src), { density: Math.ceil((size / 64) * 72 * 1.5) }).resize(size, size).png().toFile(out);
await png(tile, 32, 'public/favicon-32.png');
await png(tile, 192, 'public/icons/icon-192.png');
await png(tile, 512, 'public/icons/icon-512.png');
await png(maskable, 512, 'public/icons/maskable-512.png');
await png(square(.82), 180, 'public/apple-touch-icon.png');
console.log('icons written');
