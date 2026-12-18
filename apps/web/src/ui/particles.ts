// Lightweight canvas particle system drawn above the battlefield.
type P = {
  x: number; y: number; vx: number; vy: number; life: number; max: number;
  size: number; color: string; drag: number; grav: number; glow: boolean; shrink: boolean;
};

export type FxStyle = 'fire' | 'shadow' | 'light' | 'arrow' | 'flood' | 'quake' | 'dust' | 'ash' | 'heal' | 'gold' | 'blood' | 'ink';

const PALETTE: Record<FxStyle, string[]> = {
  fire: ['#ffdf8a', '#ff9d3a', '#ff5a1f', '#c42b0c'],
  shadow: ['#3b1f4a', '#5b2d6e', '#1a0f22', '#8f3fb0'],
  light: ['#ffffff', '#fff6c8', '#cfe6ff', '#ffe9a6'],
  arrow: ['#e9dcc0', '#bfae8a'],
  flood: ['#e8f6ff', '#9fd2f0', '#5aa4d0', '#ffffff'],
  quake: ['#8a6b44', '#6b5233', '#a88a5c'],
  dust: ['#cdb991', '#a8916a', '#e6d6b3'],
  ash: ['#3a332b', '#57493a', '#8a7a66', '#1f1a15'],
  heal: ['#b9ffb0', '#6be37a', '#eaffd8'],
  gold: ['#fff1a8', '#ffd24a', '#e8a91c'],
  blood: ['#7a0f0f', '#a51c1c', '#4d0909'],
  ink: ['#1b140c', '#3a2a18'],
};

class Particles {
  canvas: HTMLCanvasElement | null = null;
  ctx: CanvasRenderingContext2D | null = null;
  ps: P[] = [];
  raf = 0;
  scale = 1;
  ambient = true;

  attach(c: HTMLCanvasElement) {
    this.canvas = c;
    this.ctx = c.getContext('2d');
    cancelAnimationFrame(this.raf);
    const loop = () => { this.step(); this.raf = requestAnimationFrame(loop); };
    loop();
  }
  detach() { cancelAnimationFrame(this.raf); this.canvas = null; this.ps = []; }

  /** Convert a client point into canvas (stage) coordinates. */
  toLocal(x: number, y: number) {
    const r = this.canvas!.getBoundingClientRect();
    return { x: ((x - r.left) / r.width) * this.canvas!.width, y: ((y - r.top) / r.height) * this.canvas!.height };
  }

  emit(cx: number, cy: number, style: FxStyle, n = 24, opts: Partial<{ speed: number; spread: number; up: number; size: number; life: number; client: boolean }> = {}) {
    if (!this.canvas) return;
    const { x, y } = opts.client === false ? { x: cx, y: cy } : this.toLocal(cx, cy);
    const pal = PALETTE[style];
    const speed = opts.speed ?? 4;
    for (let i = 0; i < n; i++) {
      const a = Math.random() * Math.PI * 2;
      const sp = (0.3 + Math.random()) * speed;
      const life = (opts.life ?? 50) * (0.5 + Math.random() * 0.8);
      this.ps.push({
        x: x + (Math.random() - 0.5) * (opts.spread ?? 10),
        y: y + (Math.random() - 0.5) * (opts.spread ?? 10),
        vx: Math.cos(a) * sp, vy: Math.sin(a) * sp - (opts.up ?? 0),
        life, max: life,
        size: (opts.size ?? 3) * (0.5 + Math.random()),
        color: pal[(Math.random() * pal.length) | 0],
        drag: style === 'ash' || style === 'dust' ? 0.94 : 0.96,
        grav: style === 'ash' ? -0.03 : style === 'fire' ? -0.08 : style === 'dust' || style === 'quake' ? 0.12 : style === 'blood' ? 0.2 : 0,
        glow: style === 'fire' || style === 'light' || style === 'heal' || style === 'gold' || style === 'shadow',
        shrink: style !== 'ash',
      });
    }
  }

  /** Animate a glowing missile between two client points. Resolves on impact. */
  missile(from: { x: number; y: number }, to: { x: number; y: number }, style: FxStyle, ms = 380): Promise<void> {
    return new Promise((res) => {
      if (!this.canvas) return res();
      const a = this.toLocal(from.x, from.y), b = this.toLocal(to.x, to.y);
      const t0 = performance.now();
      const arc = style === 'arrow' ? -60 : -120;
      const tick = () => {
        const t = Math.min(1, (performance.now() - t0) / ms);
        const e = t * t * (3 - 2 * t);
        const x = a.x + (b.x - a.x) * e;
        const y = a.y + (b.y - a.y) * e + Math.sin(Math.PI * e) * arc;
        this.emit(x, y, style === 'arrow' ? 'arrow' : style, style === 'arrow' ? 2 : 6, { client: false, speed: 1, size: style === 'arrow' ? 2 : 4, life: 22, spread: 4 });
        if (t < 1) requestAnimationFrame(tick);
        else { this.emit(b.x, b.y, style, 40, { client: false, speed: 5, size: 4 }); res(); }
      };
      tick();
    });
  }

  step() {
    const c = this.ctx, cv = this.canvas;
    if (!c || !cv) return;
    c.clearRect(0, 0, cv.width, cv.height);
    if (this.ambient && Math.random() < 0.25) {
      // drifting motes of light / dust in the air
      this.ps.push({
        x: Math.random() * cv.width, y: cv.height + 10, vx: (Math.random() - 0.5) * 0.3, vy: -0.3 - Math.random() * 0.5,
        life: 400, max: 400, size: 1 + Math.random() * 1.6, color: Math.random() < 0.6 ? '#ffe7b0' : '#fff8e0',
        drag: 1, grav: 0, glow: true, shrink: false,
      });
    }
    const next: P[] = [];
    for (const p of this.ps) {
      p.vx *= p.drag; p.vy = p.vy * p.drag + p.grav;
      p.x += p.vx; p.y += p.vy;
      p.life--;
      if (p.life <= 0) continue;
      next.push(p);
      const k = p.life / p.max;
      const s = p.shrink ? p.size * (0.3 + 0.7 * k) : p.size;
      c.globalAlpha = Math.min(1, k * 1.6) * (p.max === 400 ? 0.35 : 1);
      c.globalCompositeOperation = p.glow ? 'lighter' : 'source-over';
      c.fillStyle = p.color;
      c.beginPath();
      c.arc(p.x, p.y, s, 0, Math.PI * 2);
      c.fill();
    }
    c.globalAlpha = 1;
    c.globalCompositeOperation = 'source-over';
    this.ps = next.length > 2500 ? next.slice(-2500) : next;
  }
}

export const particles = new Particles();
