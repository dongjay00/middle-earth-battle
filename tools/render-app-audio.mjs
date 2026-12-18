// Renders the web game's procedural sounds (apps/web/src/ui/sound.ts recipes) to WAV files for the mobile app.
// Run with the web dev server up:  sh tools/run-ego.sh tools/render-app-audio.mjs apps/mobile/assets/sfx
// Same synthesis as the web (oscillators, noise bursts, envelopes, filters), rendered offline.
// OUT is filled in by the runner (tools/run-ego.sh), which pipes this file to ego-browser.
const OUT = globalThis.OUT_DIR ?? '__OUT__';
const task = await taskSpace('middle-earth-battle audio');
const page = task.page('p1');
await page.goto('http://localhost:5317/');
const files = await page.evaluate(async () => {
  const SR = 22050;
  const wav = (buf) => {
    const d = buf.getChannelData(0); const n = d.length;
    const ab = new ArrayBuffer(44 + n * 2); const v = new DataView(ab);
    const w = (o, s) => [...s].forEach((ch, i) => v.setUint8(o + i, ch.charCodeAt(0)));
    w(0, 'RIFF'); v.setUint32(4, 36 + n * 2, true); w(8, 'WAVE'); w(12, 'fmt '); v.setUint32(16, 16, true);
    v.setUint16(20, 1, true); v.setUint16(22, 1, true); v.setUint32(24, SR, true); v.setUint32(28, SR * 2, true);
    v.setUint16(32, 2, true); v.setUint16(34, 16, true); w(36, 'data'); v.setUint32(40, n * 2, true);
    for (let i = 0; i < n; i++) v.setInt16(44 + i * 2, Math.max(-1, Math.min(1, d[i])) * 32767, true);
    let s = ''; const b = new Uint8Array(ab); for (let i = 0; i < b.length; i += 8192) s += String.fromCharCode(...b.subarray(i, i + 8192));
    return btoa(s);
  };
  const render = async (dur, recipe) => {
    const c = new OfflineAudioContext(1, Math.ceil(SR * dur), SR);
    const master = c.createGain(); master.gain.value = 0.5; master.connect(c.destination);
    const env = (g, t, a, peak, dcy) => { g.gain.setValueAtTime(0.0001, t); g.gain.exponentialRampToValueAtTime(peak, t + a); g.gain.exponentialRampToValueAtTime(0.0001, t + a + dcy); };
    const tone = (freq, d, type, vol, when = 0, glideTo) => {
      const t = when; const o = c.createOscillator(); const g = c.createGain();
      o.type = type; o.frequency.setValueAtTime(freq, t); if (glideTo) o.frequency.exponentialRampToValueAtTime(glideTo, t + d);
      env(g, t, 0.01, vol, d); o.connect(g).connect(master); o.start(t); o.stop(t + d + 0.05);
    };
    const burst = (d, ff, vol, type = 'lowpass', when = 0, q = 1) => {
      const t = when; const b = c.createBuffer(1, Math.ceil(SR * d), SR); const ch = b.getChannelData(0);
      for (let i = 0; i < ch.length; i++) ch[i] = Math.random() * 2 - 1;
      const n = c.createBufferSource(); n.buffer = b; const f = c.createBiquadFilter(); f.type = type; f.frequency.value = ff; f.Q.value = q;
      const g = c.createGain(); env(g, t, 0.005, vol, d); n.connect(f).connect(g).connect(master); n.start(t);
    };
    recipe({ c, master, tone, burst });
    return wav(await c.startRendering());
  };
  const R = {
    click: [0.15, ({ tone }) => tone(520, 0.06, 'triangle', 0.15)],
    draw: [0.25, ({ burst }) => burst(0.18, 3000, 0.25, 'bandpass', 0, 0.8)],
    play: [0.4, ({ burst, tone }) => { burst(0.25, 400, 0.6); tone(110, 0.3, 'sine', 0.5, 0, 60); }],
    summon: [0.45, ({ burst, tone }) => { burst(0.35, 250, 0.7); tone(80, 0.35, 'sine', 0.6, 0, 40); }],
    spell: [0.8, ({ burst, tone }) => { [660, 880, 1320].forEach((f, i) => tone(f, 0.5, 'sine', 0.12, i * 0.06)); burst(0.5, 5000, 0.1, 'highpass'); }],
    whoosh: [0.35, ({ burst }) => burst(0.3, 1200, 0.35, 'bandpass', 0, 0.5)],
    hit: [0.3, ({ burst, tone }) => { burst(0.12, 1800, 0.6); tone(140, 0.18, 'square', 0.2, 0, 50); }],
    bigHit: [0.6, ({ burst, tone }) => { burst(0.4, 600, 0.9); tone(70, 0.5, 'sine', 0.8, 0, 30); }],
    block: [0.4, ({ tone }) => { tone(1400, 0.25, 'triangle', 0.25); tone(2100, 0.3, 'sine', 0.12, 0.02); }],
    heal: [0.75, ({ tone }) => [523, 659, 784, 1046].forEach((f, i) => tone(f, 0.35, 'sine', 0.12, i * 0.07))],
    death: [0.7, ({ burst }) => { burst(0.6, 300, 0.6); burst(0.5, 2000, 0.15, 'highpass', 0.05); }],
    buff: [0.3, ({ tone }) => tone(440, 0.2, 'triangle', 0.15, 0, 880)],
    fire: [0.8, ({ burst }) => burst(0.7, 800, 0.6, 'lowpass', 0, 0.3)],
    shadow: [1.0, ({ burst, tone }) => { tone(90, 0.9, 'sawtooth', 0.15, 0, 45); burst(0.8, 200, 0.3); }],
    arrow: [0.25, ({ burst }) => burst(0.15, 4000, 0.3, 'highpass')],
    horn: [1.4, ({ c, master }) => {
      const o = c.createOscillator(); const f = c.createBiquadFilter(); const g = c.createGain();
      o.type = 'sawtooth'; o.frequency.setValueAtTime(146, 0); o.frequency.linearRampToValueAtTime(220, 0.25);
      f.type = 'lowpass'; f.frequency.setValueAtTime(400, 0); f.frequency.linearRampToValueAtTime(1400, 0.3);
      g.gain.setValueAtTime(0.0001, 0); g.gain.exponentialRampToValueAtTime(0.25, 0.1); g.gain.setValueAtTime(0.25, 0.7); g.gain.exponentialRampToValueAtTime(0.0001, 1.2);
      o.connect(f).connect(g).connect(master); o.start(0); o.stop(1.3);
    }],
    corruption: [0.8, ({ tone }) => { tone(220, 0.6, 'sawtooth', 0.08, 0, 110); tone(233, 0.6, 'sawtooth', 0.08, 0, 116); }],
    victory: [2.0, ({ tone }) => [392, 523, 659, 784].forEach((f, i) => tone(f, 1.4, 'triangle', 0.14, i * 0.12))],
    defeat: [2.2, ({ tone }) => [220, 207, 174, 130].forEach((f, i) => tone(f, 1.2, 'sine', 0.18, i * 0.25))],
    page: [0.3, ({ burst }) => burst(0.25, 2500, 0.2, 'bandpass', 0, 0.6)],
  };
  const out = {};
  for (const [k, [d, fn]] of Object.entries(R)) out[k] = await render(d, fn);

  // ambient music (drone + sparse harp plucks), rendered long and cross-faded into a seamless loop
  const music = async (mood) => {
    const LEN = 64, XF = 6, dur = LEN + XF;
    const c = new OfflineAudioContext(1, SR * dur, SR);
    const out = c.createGain(); out.gain.value = mood === 'battle' ? 0.16 : 0.2;
    const master = c.createGain(); master.gain.value = 0.5; out.connect(master).connect(c.destination);
    const delay = c.createDelay(1.5); delay.delayTime.value = 0.42; const fb = c.createGain(); fb.gain.value = 0.38;
    const wet = c.createBiquadFilter(); wet.type = 'lowpass'; wet.frequency.value = 2200;
    delay.connect(fb).connect(delay); delay.connect(wet).connect(out);
    const root = 73.42;
    [root, root * 1.5, root * 2].forEach((f, i) => {
      const o = c.createOscillator(); o.type = i === 1 ? 'triangle' : 'sine'; o.frequency.value = f;
      const g = c.createGain(); g.gain.value = i === 0 ? 0.35 : 0.12;
      const lfo = c.createOscillator(); lfo.frequency.value = 1 / 32 * (i + 1); // whole cycles in 64 s keep the loop seamless
      const lg = c.createGain(); lg.gain.value = 0.06; lfo.connect(lg).connect(g.gain); lfo.start(0);
      o.connect(g).connect(out); o.start(0);
    });
    const scale = mood === 'battle' ? [0, 1, 3, 5, 7, 8, 10] : [0, 2, 3, 5, 7, 9, 10];
    let t = 1.5;
    while (t < dur - 2.5) {
      const deg = scale[Math.floor(Math.random() * scale.length)];
      const f = root * (Math.random() < 0.5 ? 4 : 8) * Math.pow(2, deg / 12);
      const o = c.createOscillator(); o.type = 'triangle'; o.frequency.value = f;
      const g = c.createGain(); g.gain.setValueAtTime(0.0001, t); g.gain.exponentialRampToValueAtTime(0.09, t + 0.01); g.gain.exponentialRampToValueAtTime(0.0001, t + 2.2);
      o.connect(g); g.connect(out); g.connect(delay); o.start(t); o.stop(t + 2.4);
      t += (mood === 'battle' ? 1.6 : 1.1) + Math.random() * 2.6;
    }
    const buf = await c.startRendering();
    const d = buf.getChannelData(0);
    // fold the tail onto the head with an equal-power cross-fade
    const n = SR * LEN, x = SR * XF;
    const loop = new OfflineAudioContext(1, n, SR).createBuffer(1, n, SR); const L = loop.getChannelData(0);
    for (let i = 0; i < n; i++) L[i] = d[i];
    for (let i = 0; i < x; i++) { const a = i / x; L[i] = d[i] * Math.sin(a * Math.PI / 2) + d[n + i] * Math.cos(a * Math.PI / 2); }
    return wav(loop);
  };
  out.music_calm = await music('calm');
  out.music_battle = await music('battle');
  return out;
});
const fs = await import('node:fs/promises');
for (const [k, b64] of Object.entries(files)) await fs.writeFile(`${OUT}${k}.wav`, Buffer.from(b64, 'base64'));
await task.finish({ keep: [] });
console.log(Object.keys(files).length, 'files written to', OUT);
