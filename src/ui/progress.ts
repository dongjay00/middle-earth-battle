const KEY = 'meb.progress.v1';

export interface Progress { cleared: string[]; wins: number; losses: number; }

export function loadProgress(): Progress {
  try {
    const p = JSON.parse(localStorage.getItem(KEY) || '');
    return { cleared: p.cleared ?? [], wins: p.wins ?? 0, losses: p.losses ?? 0 };
  } catch { return { cleared: [], wins: 0, losses: 0 }; }
}
export function saveProgress(p: Progress) { localStorage.setItem(KEY, JSON.stringify(p)); }
export function markCleared(id: string) {
  const p = loadProgress();
  if (!p.cleared.includes(id)) p.cleared.push(id);
  saveProgress(p);
}
export function recordResult(win: boolean) {
  const p = loadProgress();
  if (win) p.wins++; else p.losses++;
  saveProgress(p);
}
