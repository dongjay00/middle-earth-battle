import { useEffect, useMemo, useRef, useState } from 'react';
import gsap from 'gsap';
import { CARDS, HEROES, hero, card } from '@meb/core/engine/ops';
import { CHAPTERS, type Chapter, type Line } from '@meb/core/story/chapters';
import { TUTORIAL_ID } from '@meb/core/tutorial/tutorial';
import { CardView, FACTION_NAME } from './CardView';
import { Emblem } from './Icons';
import { artUrl, heroArt, credits, isMono, cardArt } from './art';
import { loadProgress } from './progress';
import { sfx, soundOn, toggleSound } from './sound';
import { particles } from './particles';

// ═══════════════════════════════════════════════════════════
//  MAIN MENU
// ═══════════════════════════════════════════════════════════
export function MainMenu({ go }: { go: (s: 'tutorial' | 'story' | 'versus' | 'decks' | 'collection' | 'credits' | 'online') => void }) {
  const [snd, setSnd] = useState(soundOn());
  const canvas = useRef<HTMLCanvasElement>(null);
  const title = useRef<HTMLDivElement>(null);
  const prog = loadProgress();
  useEffect(() => {
    if (canvas.current) particles.attach(canvas.current);
    const iv = setInterval(() => particles.emit(800, 940, 'fire', 4, { client: false, speed: 1.5, up: 2.5, life: 160, size: 2.2, spread: 1500 }), 120);
    if (title.current) gsap.from(title.current.children, { y: 30, opacity: 0, duration: 1.2, stagger: 0.18, ease: 'power3.out' });
    gsap.from('.menu-btn', { y: 24, opacity: 0, duration: 0.7, stagger: 0.08, delay: 0.5, ease: 'power2.out' });
    return () => { clearInterval(iv); particles.detach(); };
  }, []);
  const item = (k: Parameters<typeof go>[0], label: string, sub: string, disabled = false) => (
    <button className={`menu-btn ${disabled ? 'disabled' : ''}`} onClick={() => { sfx.click(); go(k); }} onPointerEnter={() => sfx.hover()}>
      <span className="mb-label">{label}</span><span className="mb-sub">{sub}</span>
    </button>
  );
  return (
    <div className="menu screen">
      <div className="menu-bg" style={{ backgroundImage: `url(${artUrl('bg_menu')})` }} />
      <div className="menu-shade" />
      <canvas ref={canvas} className="fx-canvas" width={1600} height={900} />
      <div className="menu-title" ref={title}>
        <div className="mt-pre">THE WAR OF THE RING</div>
        <div className="mt-main">가운데땅 전투</div>
        <div className="mt-rule"><span /><i>✦</i><span /></div>
        <div className="mt-sub">반지 전쟁의 카드 연대기</div>
      </div>
      <div className="menu-list">
        {item('tutorial', '튜토리얼', prog.cleared.includes(TUTORIAL_ID) ? '규칙 다시 익히기 · 완료' : '처음이라면 여기부터')}
        {item('story', '스토리', `『호빗』에서 『반지의 제왕』까지 · ${CHAPTERS.filter((c) => prog.cleared.includes(c.id)).length}/${CHAPTERS.length}장`)}
        {item('versus', '1인 대전', '컴퓨터와 겨루기')}
        {item('decks', '덱 편집', '나만의 30장 덱 만들기')}
        {item('collection', '카드 도감', `${Object.values(CARDS).filter((c) => !c.token && !c.story).length}장의 카드`)}
        {item('online', '온라인 대전', '준비 중', true)}
      </div>
      <div className="menu-corner">
        <button className="snd-toggle" onClick={() => setSnd(toggleSound())}>{snd ? '♪ 소리 켜짐' : '♪ 소리 꺼짐'}</button>
        <button className="snd-toggle" onClick={() => { sfx.click(); go('credits'); }}>그림 출처</button>
      </div>
      <div className="menu-foot">비상업 팬 프로젝트 · J.R.R. 톨킨의 작품에 바칩니다 · 전적 {prog.wins}승 {prog.losses}패 · v{__APP_VERSION__}</div>
    </div>
  );
}

// ═══════════════════════════════════════════════════════════
//  STORY MAP
// ═══════════════════════════════════════════════════════════
export function StoryMap({ onBack, onPick }: { onBack: () => void; onPick: (c: Chapter) => void }) {
  const prog = loadProgress();
  const [sel, setSel] = useState<Chapter | null>(null);
  const unlocked = (i: number) => i === 0 || prog.cleared.includes(CHAPTERS[i - 1].id);
  const xy = (c: Chapter) => `${c.map.x * 16} ${c.map.y * 9}`;
  const legs: { d: string; done: boolean }[] = [];
  CHAPTERS.forEach((c, i) => {
    const prev = CHAPTERS[i - 1];
    if (prev && prev.book === c.book) legs.push({ d: `M${xy(prev)} L${xy(c)}`, done: prog.cleared.includes(c.id) });
  });
  return (
    <div className="story-map screen">
      <div className="me-map"><img src={artUrl('map_world')} alt="" draggable={false} /></div>
      <svg className="map-path" viewBox="0 0 1600 900" preserveAspectRatio="none">{legs.map((l, i) => <path key={i} d={l.d} className={l.done ? "done" : ""} />)}</svg>
      <ScreenHeader title="스토리" sub="뜻밖의 여정에서 반지의 귀환까지" onBack={onBack} />
      {CHAPTERS.map((c, i) => {
        const done = prog.cleared.includes(c.id);
        const open = unlocked(i);
        return (
          <div key={c.id} className={`map-node ${done ? 'done' : ''} ${open ? 'open' : 'locked'} ${sel?.id === c.id ? 'sel' : ''}`}
            style={{ left: `${c.map.x}%`, top: `${c.map.y}%`, animationDelay: `${0.15 + i * 0.05}s` }}
            onClick={() => { if (open) { sfx.page(); setSel(c); } }} onPointerEnter={() => open && sfx.hover()}>
            <div className="mn-seal">{done ? '✓' : open ? c.num : '🔒'}</div>
            <div className="mn-label">{c.title}</div>
          </div>
        );
      })}
      {sel && (
        <div className="chapter-panel">
          <div className="cp-art"><img src={artUrl(sel.art)} alt="" className={isMono(sel.art) ? 'mono' : ''} /></div>
          <div className="cp-book">『{sel.book}』 제{sel.num}장</div>
          <div className="cp-title">{sel.title}</div>
          <div className="cp-place">{sel.place}</div>
          <div className="cp-vs">
            <span>{hero(sel.setup.heroes[0]).name}</span><i>VS</i><span>{hero(sel.setup.heroes[1]).name}</span>
          </div>
          <div className="cp-goal">{sel.goal}</div>
          <div className="cp-btns">
            <button className="btn-ghost" onClick={() => setSel(null)}>닫기</button>
            <button className="btn-primary" onClick={() => { sfx.horn(); onPick(sel); }}>여정 시작</button>
          </div>
        </div>
      )}
    </div>
  );
}

// ═══════════════════════════════════════════════════════════
//  DIALOGUE (visual-novel style)
// ═══════════════════════════════════════════════════════════
export function Dialogue({ lines, bg, title, onDone }: { lines: Line[]; bg: string; title: string; onDone: () => void }) {
  const [i, setI] = useState(0);
  const [shown, setShown] = useState('');
  const line = lines[i];
  const typing = shown.length < (line?.text.length ?? 0);
  useEffect(() => {
    if (!line) return;
    setShown('');
    let k = 0;
    const iv = setInterval(() => { k += 1; setShown(line.text.slice(0, k)); if (k >= line.text.length) clearInterval(iv); }, 28);
    gsap.fromTo('.dlg-box', { y: 12, opacity: 0.6 }, { y: 0, opacity: 1, duration: 0.3 });
    if (line.portrait) gsap.fromTo('.dlg-portrait', { x: -30, opacity: 0 }, { x: 0, opacity: 1, duration: 0.45 });
    return () => clearInterval(iv);
  }, [i]); // eslint-disable-line
  const next = () => {
    if (typing) { setShown(line.text); return; }
    sfx.page();
    if (i + 1 >= lines.length) onDone(); else setI(i + 1);
  };
  if (!line) return null;
  const narr = line.who === '해설';
  return (
    <div className="dialogue screen" onClick={next}>
      <div className="dlg-bg" style={{ backgroundImage: `url(${artUrl(bg)})` }} />
      <div className="dlg-shade" />
      <div className="dlg-title">{title}</div>
      {line.portrait && !narr && (
        <div className="dlg-portrait" key={line.portrait}>
          <img src={portraitUrl(line.portrait)} alt="" />
        </div>
      )}
      <div className={`dlg-box ${narr ? 'narr' : ''}`}>
        {!narr && <div className="dlg-who">{line.who}</div>}
        <div className="dlg-text">{shown}<span className={`dlg-caret ${typing ? '' : 'blink'}`}>{typing ? '' : '▼'}</span></div>
      </div>
      <button className="dlg-skip" onClick={(e) => { e.stopPropagation(); onDone(); }}>건너뛰기 »</button>
    </div>
  );
}
const portraitUrl = (key: string) => (key.startsWith('hero_') && HEROES[key.slice(5)] ? artUrl(HEROES[key.slice(5)].art) : CARDS[key] ? cardArt(key) : artUrl(key));

// ═══════════════════════════════════════════════════════════
//  COLLECTION
// ═══════════════════════════════════════════════════════════
export function Collection({ onBack }: { onBack: () => void }) {
  const [f, setF] = useState<string>('all');
  const [big, setBig] = useState<string | null>(null);
  const all = Object.values(CARDS).filter((c) => !c.story && (!c.token || ['one_ring', 'black_arrow', 'white_gandalf', 'kili'].includes(c.id)))
    .sort((a, b) => a.cost - b.cost || a.name.localeCompare(b.name));
  const list = f === 'all' ? all : all.filter((c) => c.faction === f);
  return (
    <div className="collection screen parchment-screen">
      <ScreenHeader title="카드 도감" sub={`${list.length}장`} onBack={onBack} />
      <div className="seg coll-tabs">
        {['all', 'gondor', 'elves', 'mordor', 'isengard', 'dwarves', 'shire', 'neutral'].map((k) => (
          <button key={k} className={f === k ? 'on' : ''} onClick={() => { sfx.click(); setF(k); }}>{k === 'all' ? '전체' : FACTION_NAME[k]}</button>
        ))}
      </div>
      <div className="coll-grid">
        {list.map((c) => <div key={c.id} className="coll-card" onClick={() => { sfx.page(); setBig(c.id); }}><CardView cardId={c.id} /></div>)}
      </div>
      {big && <div className="modal" onClick={() => setBig(null)}><div className="coll-big"><CardView cardId={big} big /></div></div>}
    </div>
  );
}

// ═══════════════════════════════════════════════════════════
//  CREDITS
// ═══════════════════════════════════════════════════════════
export function Credits({ onBack }: { onBack: () => void }) {
  const cr = credits();
  const byArtist = useMemo(() => {
    const m = new Map<string, { key: string; title: string; source: string; license: string }[]>();
    Object.entries(cr).forEach(([key, c]) => {
      const a = c.artist || '작자 미상';
      if (!m.has(a)) m.set(a, []);
      m.get(a)!.push({ key, title: c.title, source: c.source, license: c.license });
    });
    return [...m.entries()].sort((a, b) => b[1].length - a[1].length);
  }, [cr]);
  return (
    <div className="credits screen parchment-screen">
      <ScreenHeader title="그림 출처" sub="모든 삽화는 위키미디어 커먼즈의 퍼블릭 도메인 작품입니다" onBack={onBack} />
      <div className="credits-body">
        <p className="cred-note">
          이 게임은 J.R.R. 톨킨의 『호빗』과 『반지의 제왕』에 바치는 <b>비상업적 팬 프로젝트</b>입니다. 작품 속 이름과 이야기에 대한 권리는
          톨킨 재단과 각 권리자에게 있습니다. 카드 그림은 귀스타브 도레, 아서 래컴, 하워드 파일, 욘 바우에르, 테오도르 키텔센 등
          저작권이 만료된 19~20세기 초 화가들의 작품을 가져와 다듬었습니다.
        </p>
        {byArtist.map(([artist, items]) => (
          <div key={artist} className="cred-artist">
            <div className="ca-name">{artist} <small>{items.length}점</small></div>
            <div className="ca-items">
              {items.map((it) => (
                <a key={it.key} href={it.source} target="_blank" rel="noreferrer" className="ca-item">
                  <img src={artUrl(it.key)} alt="" loading="lazy" />
                  <span>{it.title}</span>
                </a>
              ))}
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}

export function ScreenHeader({ title, sub, onBack }: { title: string; sub?: string; onBack: () => void }) {
  return (
    <div className="screen-header">
      <button className="btn-ghost" onClick={() => { sfx.click(); onBack(); }}>‹ 돌아가기</button>
      <div className="sh-title">{title}{sub && <small>{sub}</small>}</div>
    </div>
  );
}
