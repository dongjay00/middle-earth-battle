// `#appexport` renders every piece of card / board chrome on its own, text-free, so tools/export-app-art.mjs (then tools/webp-app-art.mjs) can
// capture each one as a transparent PNG for the mobile app (apps/mobile/assets/ui). Each piece sits in a box padded by
// PAD units on every side (frames overhang their nominal size: ribbon tails, gems, badges).
import { CardFrame, HeroFrame, LocationFrame, PowerFrame, SvgDefs, TokenFrame } from './CardFrame';
import { CardBack } from './CardView';
import { Emblem } from './Icons';
import type { CardType, Faction, Rarity } from '@meb/core/engine/types';

export const PAD = 12;
const FACTIONS: Faction[] = ['gondor', 'elves', 'mordor', 'isengard', 'dwarves', 'shire', 'neutral', 'shadow'];
const RARITIES: Rarity[] = ['common', 'rare', 'epic', 'legendary'];
const TYPES: CardType[] = ['unit', 'spell', 'location'];

function Piece({ name, w, h, children }: { name: string; w: number; h: number; children: React.ReactNode }) {
  return (
    <div data-export={name} style={{ position: 'relative', width: w + PAD * 2, height: h + PAD * 2, display: 'inline-block', margin: 4 }}>
      <div style={{ position: 'absolute', left: PAD, top: PAD, width: w, height: h }}>{children}</div>
    </div>
  );
}

export function AppExport() {
  return (
    <div className="app-export">
      <SvgDefs />
      <style>{`
        html, body, #root { background: transparent !important; overflow: visible !important; height: auto !important; }
        .app-export text, .app-export textPath { display: none; }
        .app-export .card-frame, .app-export .token-frame, .app-export .hero-frame, .app-export .power-frame, .app-export .loc-frame { position: absolute; inset: 0; width: 100%; height: 100%; }
      `}</style>
      {/* card layers: vellum (under the art), frame (over the art), emblem watermark */}
      {FACTIONS.map((f) => (
        <Piece key={`v${f}`} name={`vellum_${f}`} w={150} h={210}>
          <div className={`card f-${f}`} style={{ filter: 'none' }}><div className="card-vellum" /></div>
        </Piece>
      ))}
      {FACTIONS.map((f) => (
        <Piece key={`e${f}`} name={`emblem_${f}`} w={100} h={100}>
          <div style={{ color: '#5a3a14' }}><Emblem faction={f} size={100} /></div>
        </Piece>
      ))}
      {TYPES.flatMap((t) => FACTIONS.flatMap((f) => RARITIES.map((r) => (
        <Piece key={`f${t}${f}${r}`} name={`frame_${t}_${f}_${r}`} w={150} h={210}>
          <CardFrame type={t} faction={f} rarity={r} name="" cost={0} attack={0} health={0} duration={0} plaque="" />
        </Piece>
      ))))}
      {/* battlefield */}
      {FACTIONS.flatMap((f) => RARITIES.flatMap((r) => [false, true].map((g) => (
        <Piece key={`t${f}${r}${g}`} name={`token_${f}_${r}${g ? '_guard' : ''}`} w={112} h={140}>
          <TokenFrame faction={f} rarity={r} guard={g} atk={0} hp={0} atkCls="" hpCls="" />
        </Piece>
      ))))}
      {FACTIONS.flatMap((f) => (['me', 'foe'] as const).map((side) => (
        <Piece key={`h${f}${side}`} name={`hero_${f}_${side}`} w={170} h={170}>
          <HeroFrame faction={f} name="" hp={30} maxHp={30} armor={0} side={side} />
        </Piece>
      )))}
      {FACTIONS.map((f) => (
        <Piece key={`p${f}`} name={`power_${f}`} w={78} h={78}>
          <PowerFrame faction={f} cost={0} name="" />
        </Piece>
      ))}
      {FACTIONS.map((f) => (
        <Piece key={`l${f}`} name={`location_${f}`} w={96} h={116}>
          <LocationFrame faction={f} turns={0} />
        </Piece>
      ))}
      <Piece name="card_back" w={150} h={210}><CardBack /></Piece>
    </div>
  );
}
