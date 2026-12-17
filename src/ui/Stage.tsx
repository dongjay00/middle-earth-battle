import { createContext, useContext, useEffect, useRef, useState } from 'react';

export const W = 1600, H = 900;

interface StageApi { scale: number; toStage: (x: number, y: number) => { x: number; y: number }; }
const Ctx = createContext<StageApi>({ scale: 1, toStage: (x, y) => ({ x, y }) });
export const useStage = () => useContext(Ctx);

/** Fixed 1600×900 design surface scaled to fit the window (letterboxed). */
export function Stage({ children }: { children: React.ReactNode }) {
  const ref = useRef<HTMLDivElement>(null);
  const [scale, setScale] = useState(1);
  const [vp, setVp] = useState({ w: W, h: H });
  useEffect(() => {
    const fit = () => { setScale(Math.min(innerWidth / W, innerHeight / H)); setVp({ w: innerWidth, h: innerHeight }); };
    fit();
    addEventListener('resize', fit);
    return () => removeEventListener('resize', fit);
  }, []);
  const api: StageApi = {
    scale,
    toStage: (x, y) => {
      const r = ref.current?.getBoundingClientRect();
      if (!r) return { x, y };
      return { x: (x - r.left) / scale, y: (y - r.top) / scale };
    },
  };
  // The viewport rarely matches 16:9 (phones are ~19.5:9). Instead of black bars, the backdrop continues the
  // current screen's surface; --ext-x/--ext-y say how far (in stage px) the viewport reaches past each stage edge.
  const extX = Math.max(0, (vp.w / scale - W) / 2), extY = Math.max(0, (vp.h / scale - H) / 2);
  const vars = { '--s': scale, '--ext-x': `${extX}px`, '--ext-y': `${extY}px` } as React.CSSProperties;
  return (
    <div className={`stage-outer ${extX > 4 || extY > 4 ? 'letterbox' : ''} ${scale < 0.7 ? 'compact' : ''}`} style={vars}>
      <div className="backdrop" />
      <div className="stage" ref={ref} style={{ width: W, height: H, transform: `translate(-50%, -50%) scale(${scale})` }}>
        <Ctx.Provider value={api}>{children}</Ctx.Provider>
      </div>
    </div>
  );
}
