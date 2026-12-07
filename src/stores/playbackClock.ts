export interface PlaybackClockSnapshot {
  playheadMs: number;
  isPlaying: boolean;
}

type Listener = (snapshot: PlaybackClockSnapshot) => void;

class PlaybackClock {
  private snapshot: PlaybackClockSnapshot = { playheadMs: 0, isPlaying: false };
  private listeners = new Set<Listener>();

  getSnapshot(): PlaybackClockSnapshot {
    return this.snapshot;
  }

  setPlayheadMs(playheadMs: number): void {
    const clamped = Math.max(0, playheadMs);
    if (clamped === this.snapshot.playheadMs) return;
    this.snapshot = { ...this.snapshot, playheadMs: clamped };
    this.notify();
  }

  setIsPlaying(isPlaying: boolean): void {
    if (isPlaying === this.snapshot.isPlaying) return;
    this.snapshot = { ...this.snapshot, isPlaying };
    this.notify();
  }

  update(next: Partial<PlaybackClockSnapshot>): void {
    const playheadMs = next.playheadMs !== undefined ? Math.max(0, next.playheadMs) : this.snapshot.playheadMs;
    const isPlaying = next.isPlaying ?? this.snapshot.isPlaying;
    if (playheadMs === this.snapshot.playheadMs && isPlaying === this.snapshot.isPlaying) return;
    this.snapshot = { playheadMs, isPlaying };
    this.notify();
  }

  subscribe(listener: Listener): () => void {
    this.listeners.add(listener);
    return () => {
      this.listeners.delete(listener);
    };
  }

  private notify(): void {
    for (const listener of this.listeners) {
      listener(this.snapshot);
    }
  }
}

export const playbackClock = new PlaybackClock();
