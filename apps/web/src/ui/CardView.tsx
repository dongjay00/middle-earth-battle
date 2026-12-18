import { memo } from 'react';
import { card } from '@meb/core/engine/ops';
import { cardArt, cardArtKey, isMono } from './art';
import { Emblem } from './Icons';
import { CardFrame, WINDOW } from './CardFrame';
import type { Keyword } from '@meb/core/engine/types';

export const KW_NAME: Record<Keyword, string> = {
  guard: '방패벽', charge: '돌격', rush: '기습', ward: '가호', stealth: '은신', poison: '모르굴 독',
};
export const KW_DESC: Record<Keyword, string> = {
  guard: '적은 방패벽을 가진 하수인부터 공격해야 합니다.',
  charge: '소환된 턴에 바로 공격할 수 있습니다.',
  rush: '소환된 턴에 적 하수인을 공격할 수 있습니다.',
  ward: '처음 받는 피해를 무시합니다.',
  stealth: '공격하기 전까지 적의 대상으로 지정되지 않습니다.',
  poison: '이 하수인에게 피해를 입은 하수인은 처치됩니다.',
};
export const TRIBE_NAME: Record<string, string> = {
  man: '인간', elf: '요정', dwarf: '난쟁이', hobbit: '호빗', wizard: '마법사', orc: '오크', uruk: '우루크하이',
  troll: '트롤', wraith: '망령', beast: '야수', ent: '엔트', spirit: '혼령', dragon: '용', goblin: '고블린', spider: '거미',
};
export const TYPE_NAME = { unit: '하수인', spell: '주문', location: '지형' } as const;
export const FACTION_NAME: Record<string, string> = {
  gondor: '곤도르 · 로한', elves: '요정', mordor: '모르도르', isengard: '아이센가드', dwarves: '에레보르', shire: '샤이어', neutral: '중립', shadow: '어둠',
};

/** Highlight keywords and numbers in rules text. */
export function RulesText({ text }: { text: string }) {
  const kws = ['방패벽', '돌격', '기습', '가호', '은신', '모르굴 독', '등장:', '유언:', '지형', '타락', '발굴', '대열'] ;
  const re = new RegExp(`(${kws.map((k) => k.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')).join('|')})`, 'g');
  const parts = text.split(re);
  return <>{parts.map((p, i) => (kws.includes(p) ? <b key={i}>{p}</b> : <span key={i}>{p}</span>))}</>;
}

interface Props {
  cardId: string;
  cost?: number;
  className?: string;
  big?: boolean;
  dim?: boolean;
}

function CardViewInner({ cardId, cost, className = '', big, dim }: Props) {
  const c = card(cardId);
  const shownCost = cost ?? c.cost;
  const artKey = cardArtKey(cardId);
  const costCls = cost !== undefined && cost < c.cost ? 'cheaper' : cost !== undefined && cost > c.cost ? 'pricier' : '';
  const plaque = c.type === 'unit' ? (c.tribe ? TRIBE_NAME[c.tribe] : FACTION_NAME[c.faction]) : TYPE_NAME[c.type];
  return (
    <div className={`card f-${c.faction} r-${c.rarity} t-${c.type} ${big ? 'big' : ''} ${dim ? 'dim' : ''} ${className}`}>
      <div className="card-vellum" />
      <div className={`card-art ${isMono(artKey) ? 'mono' : 'color'}`} style={{ clipPath: `path('${WINDOW[c.type]}')` }}>
        <img src={cardArt(cardId)} alt="" draggable={false} style={{ objectPosition: c.artPos ?? 'center 30%' }} />
        <div className="art-vignette" />
      </div>
      <div className="card-emblem"><Emblem faction={c.faction} size={44} /></div>
      <div className="card-text">
        {big && c.title && <div className="ttl">{c.title}</div>}
        <div className="rules"><RulesText text={c.text} /></div>
        {big && c.flavor && <div className="flavor">{c.flavor}</div>}
      </div>
      <CardFrame type={c.type} faction={c.faction} rarity={c.rarity} name={c.name} cost={shownCost} costCls={costCls}
        attack={c.attack} health={c.health} duration={c.duration} plaque={plaque} />
      {c.rarity === 'legendary' && <div className="legend-crest" />}
    </div>
  );
}
export const CardView = memo(CardViewInner);

export function CardBack({ className = '' }: { className?: string }) {
  return (
    <div className={`card-back ${className}`}>
      <svg viewBox="0 0 150 210" className="cb-svg">
        <defs>
          <linearGradient id="cb-gold" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stopColor="#fff2b8" /><stop offset=".45" stopColor="#d6a23c" /><stop offset="1" stopColor="#7a4a0c" />
          </linearGradient>
        </defs>
        <rect x="7" y="7" width="136" height="196" rx="6" fill="none" stroke="url(#cb-gold)" strokeWidth="1.6" />
        <rect x="12" y="12" width="126" height="186" rx="4" fill="none" stroke="url(#cb-gold)" strokeWidth=".7" strokeDasharray="1 2.5" />
        {[[12, 12, 1, 1], [138, 12, -1, 1], [12, 198, 1, -1], [138, 198, -1, -1]].map(([x, y, sx, sy], i) => (
          <path key={i} transform={`translate(${x} ${y}) scale(${sx} ${sy})`} d="M0 18C0 8 8 0 18 0C14 4 11 7 10 10C7 11 4 14 0 18ZM5 5C8 3 11 2 14 2" fill="url(#cb-gold)" stroke="#2a1606" strokeWidth=".5" />
        ))}
        <g transform="translate(75 105)">
          <circle r="34" fill="none" stroke="url(#cb-gold)" strokeWidth="5" />
          <circle r="40" fill="none" stroke="url(#cb-gold)" strokeWidth=".8" strokeDasharray="2 3" />
          <circle r="27" fill="none" stroke="url(#cb-gold)" strokeWidth=".7" />
          {Array.from({ length: 8 }, (_, i) => (
            <path key={i} d="M0 -52L3 -44L0 -41L-3 -44Z" fill="url(#cb-gold)" transform={`rotate(${i * 45})`} />
          ))}
          <path d="M0 -20L5 -5L20 0L5 5L0 20L-5 5L-20 0L-5 -5Z" fill="url(#cb-gold)" opacity=".9" />
        </g>
        <path d="M40 30H110M40 180H110" stroke="url(#cb-gold)" strokeWidth=".8" />
      </svg>
    </div>
  );
}
