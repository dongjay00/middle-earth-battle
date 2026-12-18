// Sound effects and ambient music. The files are the web game's procedural sounds rendered offline
// (scripts/render-app-audio.mjs), so both versions sound the same.
import { createAudioPlayer, setAudioModeAsync, type AudioPlayer } from 'expo-audio';
import { getData, setSound } from './storage';

const SRC = {
  click: require('../../assets/sfx/click.wav'),
  draw: require('../../assets/sfx/draw.wav'),
  play: require('../../assets/sfx/play.wav'),
  summon: require('../../assets/sfx/summon.wav'),
  spell: require('../../assets/sfx/spell.wav'),
  whoosh: require('../../assets/sfx/whoosh.wav'),
  hit: require('../../assets/sfx/hit.wav'),
  bigHit: require('../../assets/sfx/bigHit.wav'),
  block: require('../../assets/sfx/block.wav'),
  heal: require('../../assets/sfx/heal.wav'),
  death: require('../../assets/sfx/death.wav'),
  buff: require('../../assets/sfx/buff.wav'),
  fire: require('../../assets/sfx/fire.wav'),
  shadow: require('../../assets/sfx/shadow.wav'),
  arrow: require('../../assets/sfx/arrow.wav'),
  horn: require('../../assets/sfx/horn.wav'),
  corruption: require('../../assets/sfx/corruption.wav'),
  victory: require('../../assets/sfx/victory.wav'),
  defeat: require('../../assets/sfx/defeat.wav'),
  page: require('../../assets/sfx/page.wav'),
};
export type Sfx = keyof typeof SRC;
const MUSIC = { calm: require('../../assets/sfx/music_calm.wav'), battle: require('../../assets/sfx/music_battle.wav') };

let ready = false;
function init() {
  if (ready) return;
  ready = true;
  // games respect the silent switch; mix with whatever else is playing
  setAudioModeAsync({ playsInSilentMode: false, interruptionMode: 'mixWithOthers' }).catch(() => {});
}

// two voices per effect so rapid repeats (several hits in a row) overlap instead of cutting off
const pools = new Map<Sfx, { players: AudioPlayer[]; next: number }>();
export function sfx(name: Sfx, volume = 1) {
  if (!getData().sound) return;
  init();
  let pool = pools.get(name);
  if (!pool) { pool = { players: [createAudioPlayer(SRC[name]), createAudioPlayer(SRC[name])], next: 0 }; pools.set(name, pool); }
  const p = pool.players[pool.next];
  pool.next = (pool.next + 1) % pool.players.length;
  try {
    p.volume = volume;
    p.seekTo(0);
    p.play();
  } catch { /* a missing audio device must never break the game */ }
}

let music: { mood: 'calm' | 'battle'; player: AudioPlayer } | null = null;
export function setMood(mood: 'calm' | 'battle') {
  if (!getData().sound) return;
  if (music?.mood === mood) { if (!music.player.playing) music.player.play(); return; }
  init();
  stopMusic();
  const player = createAudioPlayer(MUSIC[mood]);
  player.loop = true;
  player.volume = mood === 'battle' ? 0.7 : 0.85;
  player.play();
  music = { mood, player };
}
export function stopMusic() {
  if (!music) return;
  try { music.player.pause(); music.player.remove(); } catch { /* */ }
  music = null;
}
export function toggleSound() {
  const on = !getData().sound;
  setSound(on);
  if (!on) stopMusic();
  return on;
}
