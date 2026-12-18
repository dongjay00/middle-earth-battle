import { createContext, useContext, useEffect, useRef, useState } from 'react';

export const W = 1600, H = 900;

interface StageApi { scale: number; toStage: (x: number, y: number) => { x: number; y: number }; }
const Ctx = createContext<StageApi>({ scale: 1, toStage: (x, y) => ({ x, y }) });
export const useStage = () => useContext(Ctx);

/** Fixed 1600×900 design surface scaled to fit the window (letterboxed). */
export function Stage({ children }: { children: React.ReactNode }) {
  const ref = useRef<HTMLDivElement>(null);
  const [scale, setScale] = useState(1);
  useEffect(() => {
    const fit = () => setScale(Math.min(innerWidth / W, innerHeight / H));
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
  return (
    <div className="stage-outer">
      <div className="stage" ref={ref} style={{ width: W, height: H, transform: `translate(-50%, -50%) scale(${scale})` }}>
        <Ctx.Provider value={api}>{children}</Ctx.Provider>
      </div>
    </div>
  );
}
