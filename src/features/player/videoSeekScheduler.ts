/**
 * Coalescing seek scheduler for HTMLVideoElement.
 *
 * During high-frequency timeline scrubbing (60-120Hz), blindly setting `video.currentTime`
 * cancels in-flight hardware decodes and freezes the preview until the user stops dragging.
 * This scheduler dispatches one seek immediately when idle and coalesces intermediate updates
 * into a single pending target that fires as soon as `seeked` completes.
 */
export class VideoSeekScheduler {
  private pendingSec: number | null = null;
  private video: HTMLVideoElement | null = null;

  attach(video: HTMLVideoElement | null): void {
    this.video = video;
    this.pendingSec = null;
  }

  requestSeek(targetSec: number): void {
    const video = this.video;
    if (!video || video.readyState === 0) return;

    const clamped = Math.max(0, targetSec);
    if (video.seeking) {
      this.pendingSec = clamped;
      return;
    }

    if (Math.abs(video.currentTime - clamped) > 0.002) {
      video.currentTime = clamped;
    }
  }

  onSeeked(): void {
    const video = this.video;
    if (!video || this.pendingSec === null) return;
    const nextSec = this.pendingSec;
    this.pendingSec = null;
    if (Math.abs(video.currentTime - nextSec) > 0.002) {
      video.currentTime = nextSec;
    }
  }

  clear(): void {
    this.pendingSec = null;
  }
}
