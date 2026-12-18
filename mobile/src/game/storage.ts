// Persistent player data (AsyncStorage): story progress, win/loss record, custom decks, sound setting.
// Loaded once at start-up into memory; writes go through and notify subscribers.
import { useSyncExternalStore } from 'react';
import AsyncStorage from '@react-native-async-storage/async-storage';
import type { DeckDef } from './shared';

export interface Progress { cleared: string[]; wins: number; losses: number }
export interface CustomDeck { id: string; name: string; faction: DeckDef['faction']; hero: string; cards: string[] }
interface Data { progress: Progress; decks: CustomDeck[]; sound: boolean }

const KEY = 'meb.data.v1';
let data: Data = { progress: { cleared: [], wins: 0, losses: 0 }, decks: [], sound: true };
const subs = new Set<() => void>();
const emit = () => subs.forEach((f) => f());
const persist = () => AsyncStorage.setItem(KEY, JSON.stringify(data)).catch(() => {});

export async function loadData() {
  try {
    const raw = await AsyncStorage.getItem(KEY);
    if (raw) {
      const d = JSON.parse(raw) as Partial<Data>;
      data = {
        progress: { cleared: d.progress?.cleared ?? [], wins: d.progress?.wins ?? 0, losses: d.progress?.losses ?? 0 },
        decks: d.decks ?? [],
        sound: d.sound ?? true,
      };
    }
  } catch { /* fresh start */ }
  emit();
}

const set = (patch: Partial<Data>) => { data = { ...data, ...patch }; persist(); emit(); };
export const getData = () => data;
export function useData() {
  return useSyncExternalStore((f) => { subs.add(f); return () => { subs.delete(f); }; }, () => data);
}

export function markCleared(id: string) {
  if (data.progress.cleared.includes(id)) return;
  set({ progress: { ...data.progress, cleared: [...data.progress.cleared, id] } });
}
export function recordResult(win: boolean) {
  const p = data.progress;
  set({ progress: { ...p, wins: p.wins + (win ? 1 : 0), losses: p.losses + (win ? 0 : 1) } });
}
export function saveDeck(d: CustomDeck) {
  const has = data.decks.some((x) => x.id === d.id);
  set({ decks: has ? data.decks.map((x) => (x.id === d.id ? d : x)) : [...data.decks, d] });
}
export function deleteDeck(id: string) { set({ decks: data.decks.filter((d) => d.id !== id) }); }
export function setSound(on: boolean) { set({ sound: on }); }
