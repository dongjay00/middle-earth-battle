// Procedural sound effects (WebAudio) — no audio files needed.
let ctx: AudioContext | null = null;
let master: GainNode | null = null;
let enabled = localStorage.getItem('meb.sound') !== 'off';

function ac() {
  if (!ctx) {
    ctx = new AudioContext();
    master = ctx.createGain();
    master.gain.value = 0.5;
    master.connect(ctx.destination);
  }
  if (ctx.state === 'suspended') ctx.resume();
  return ctx;
}
export function soundOn() { return enabled; }
export function toggleSound() {
  enabled = !enabled;
  localStorage.setItem('meb.sound', enabled ? 'on' : 'off');
  if (!enabled) stopMusic(); else startMusic(lastMood);
  return enabled;
}
let lastMood: 'calm' | 'battle' = 'calm';
/** Switch music mood (restarts only when the mood changes). */
export function setMood(m: 'calm' | 'battle') {
  if (m === lastMood && musicNodes) return;
  lastMood = m;
  startMusic(m);
}

function noise(dur: number) {
  const c = ac();
  const b = c.createBuffer(1, Math.ceil(c.sampleRate * dur), c.sampleRate);
  const d = b.getChannelData(0);
  for (let i = 0; i < d.length; i++) d[i] = Math.random() * 2 - 1;
  const src = c.createBufferSource();
  src.buffer = b;
  return src;
}
function env(g: GainNode, t: number, a: number, peak: number, dcy: number) {
  g.gain.setValueAtTime(0.0001, t);
  g.gain.exponentialRampToValueAtTime(peak, t + a);
  g.gain.exponentialRampToValueAtTime(0.0001, t + a + dcy);
}
function tone(freq: number, dur: number, type: OscillatorType, vol: number, when = 0, glideTo?: number) {
  const c = ac();
  const t = c.currentTime + when;
  const o = c.createOscillator();
  const g = c.createGain();
  o.type = type;
  o.frequency.setValueAtTime(freq, t);
  if (glideTo) o.frequency.exponentialRampToValueAtTime(glideTo, t + dur);
  env(g, t, 0.01, vol, dur);
  o.connect(g).connect(master!);
  o.start(t);
  o.stop(t + dur + 0.05);
}
function burst(dur: number, filterFreq: number, vol: number, type: BiquadFilterType = 'lowpass', when = 0, q = 1) {
  const c = ac();
  const t = c.currentTime + when;
  const n = noise(dur);
  const f = c.createBiquadFilter();
  f.type = type;
  f.frequency.value = filterFreq;
  f.Q.value = q;
  const g = c.createGain();
  env(g, t, 0.005, vol, dur);
  n.connect(f).connect(g).connect(master!);
  n.start(t);
}

export const sfx = {
  click() { if (!enabled) return; tone(520, 0.06, 'triangle', 0.15); },
  hover() { if (!enabled) return; tone(900, 0.03, 'sine', 0.04); },
  draw() { if (!enabled) return; burst(0.18, 3000, 0.25, 'bandpass', 0, 0.8); },
  play() { if (!enabled) return; burst(0.25, 400, 0.6); tone(110, 0.3, 'sine', 0.5, 0, 60); },
  summon() { if (!enabled) return; burst(0.35, 250, 0.7); tone(80, 0.35, 'sine', 0.6, 0, 40); },
  spell() { if (!enabled) return; [660, 880, 1320].forEach((f, i) => tone(f, 0.5, 'sine', 0.12, i * 0.06)); burst(0.5, 5000, 0.1, 'highpass'); },
  whoosh() { if (!enabled) return; burst(0.3, 1200, 0.35, 'bandpass', 0, 0.5); },
  hit() { if (!enabled) return; burst(0.12, 1800, 0.6); tone(140, 0.18, 'square', 0.2, 0, 50); },
  bigHit() { if (!enabled) return; burst(0.4, 600, 0.9); tone(70, 0.5, 'sine', 0.8, 0, 30); },
  block() { if (!enabled) return; tone(1400, 0.25, 'triangle', 0.25); tone(2100, 0.3, 'sine', 0.12, 0.02); },
  heal() { if (!enabled) return; [523, 659, 784, 1046].forEach((f, i) => tone(f, 0.35, 'sine', 0.12, i * 0.07)); },
  death() { if (!enabled) return; burst(0.6, 300, 0.6); burst(0.5, 2000, 0.15, 'highpass', 0.05); },
  buff() { if (!enabled) return; tone(440, 0.2, 'triangle', 0.15, 0, 880); },
  fire() { if (!enabled) return; burst(0.7, 800, 0.6, 'lowpass', 0, 0.3); },
  shadow() { if (!enabled) return; tone(90, 0.9, 'sawtooth', 0.15, 0, 45); burst(0.8, 200, 0.3); },
  arrow() { if (!enabled) return; burst(0.15, 4000, 0.3, 'highpass'); },
  horn() {
    if (!enabled) return;
    const c = ac(); const t = c.currentTime;
    const o = c.createOscillator(); const f = c.createBiquadFilter(); const g = c.createGain();
    o.type = 'sawtooth'; o.frequency.setValueAtTime(146, t); o.frequency.linearRampToValueAtTime(220, t + 0.25);
    f.type = 'lowpass'; f.frequency.setValueAtTime(400, t); f.frequency.linearRampToValueAtTime(1400, t + 0.3);
    g.gain.setValueAtTime(0.0001, t); g.gain.exponentialRampToValueAtTime(0.25, t + 0.1); g.gain.setValueAtTime(0.25, t + 0.7); g.gain.exponentialRampToValueAtTime(0.0001, t + 1.2);
    o.connect(f).connect(g).connect(master!); o.start(t); o.stop(t + 1.3);
  },
  corruption() { if (!enabled) return; tone(220, 0.6, 'sawtooth', 0.08, 0, 110); tone(233, 0.6, 'sawtooth', 0.08, 0, 116); },
  victory() { if (!enabled) return; [392, 523, 659, 784].forEach((f, i) => tone(f, 1.4, 'triangle', 0.14, i * 0.12)); },
  defeat() { if (!enabled) return; [220, 207, 174, 130].forEach((f, i) => tone(f, 1.2, 'sine', 0.18, i * 0.25)); },
  page() { if (!enabled) return; burst(0.25, 2500, 0.2, 'bandpass', 0, 0.6); },
};

// ─── ambient music: low drone + sparse harp plucks (D dorian) ───
let musicNodes: { stop: () => void } | null = null;
export function startMusic(mood: 'calm' | 'battle' = 'calm') {
  if (!enabled) return;
  stopMusic();
  const c = ac();
  const out = c.createGain();
  out.gain.value = 0.0001;
  out.gain.exponentialRampToValueAtTime(mood === 'battle' ? 0.16 : 0.2, c.currentTime + 3);
  // simple feedback delay as a "hall"
  const delay = c.createDelay(1.5); delay.delayTime.value = 0.42;
  const fb = c.createGain(); fb.gain.value = 0.38;
  const wet = c.createBiquadFilter(); wet.type = 'lowpass'; wet.frequency.value = 2200;
  delay.connect(fb).connect(delay); delay.connect(wet).connect(out);
  out.connect(master!);
  const root = mood === 'battle' ? 73.42 : 73.42; // D2
  const drones = [root, root * 1.5, root * 2].map((f, i) => {
    const o = c.createOscillator(); o.type = i === 1 ? 'triangle' : 'sine'; o.frequency.value = f;
    const g = c.createGain(); g.gain.value = i === 0 ? 0.35 : 0.12;
    const lfo = c.createOscillator(); lfo.frequency.value = 0.07 + i * 0.03;
    const lg = c.createGain(); lg.gain.value = 0.06; lfo.connect(lg).connect(g.gain); lfo.start();
    o.connect(g).connect(out); o.start();
    return [o, lfo];
  }).flat();
  const scale = mood === 'battle' ? [0, 1, 3, 5, 7, 8, 10] : [0, 2, 3, 5, 7, 9, 10];
  let alive = true;
  const pluck = () => {
    if (!alive) return;
    const t = c.currentTime;
    const deg = scale[Math.floor(Math.random() * scale.length)];
    const oct = Math.random() < 0.5 ? 4 : 8;
    const f = root * oct * Math.pow(2, deg / 12);
    const o = c.createOscillator(); o.type = 'triangle'; o.frequency.value = f;
    const g = c.createGain(); g.gain.setValueAtTime(0.0001, t); g.gain.exponentialRampToValueAtTime(0.09, t + 0.01); g.gain.exponentialRampToValueAtTime(0.0001, t + 2.2);
    o.connect(g); g.connect(out); g.connect(delay); o.start(t); o.stop(t + 2.4);
    setTimeout(pluck, (mood === 'battle' ? 1600 : 1100) + Math.random() * 2600);
  };
  setTimeout(pluck, 1500);
  musicNodes = {
    stop: () => {
      alive = false;
      const t = c.currentTime;
      out.gain.cancelScheduledValues(t); out.gain.setValueAtTime(out.gain.value, t); out.gain.exponentialRampToValueAtTime(0.0001, t + 1.2);
      setTimeout(() => { drones.forEach((o) => { try { o.stop(); } catch { /* */ } }); out.disconnect(); }, 1400);
    },
  };
}
export function stopMusic() { musicNodes?.stop(); musicNodes = null; }
