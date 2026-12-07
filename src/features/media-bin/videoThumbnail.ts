import { convertFileSrc } from '@tauri-apps/api/core';

const thumbnailCache = new Map<string, string>();
const inFlight = new Map<string, Promise<string | null>>();

let queueTail: Promise<void> = Promise.resolve();

function extractFrameOnce(path: string): Promise<string | null> {
  return new Promise((resolve) => {
    const video = document.createElement('video');
    video.muted = true;
    video.playsInline = true;
    video.preload = 'metadata';

    let settled = false;
    const finish = (result: string | null) => {
      if (settled) return;
      settled = true;
      clearTimeout(timeoutId);
      video.removeEventListener('loadeddata', onLoadedData);
      video.removeEventListener('seeked', onSeeked);
      video.removeEventListener('error', onError);
      video.pause();
      video.removeAttribute('src');
      video.load();
      resolve(result);
    };

    const timeoutId = window.setTimeout(() => finish(null), 5000);

    const drawCurrentFrame = () => {
      try {
        const vw = video.videoWidth || 160;
        const vh = video.videoHeight || 90;
        const targetW = 128;
        const targetH = Math.max(72, Math.round((targetW * vh) / vw));
        const canvas = document.createElement('canvas');
        canvas.width = targetW;
        canvas.height = targetH;
        const ctx = canvas.getContext('2d');
        if (!ctx) {
          finish(null);
          return;
        }
        ctx.drawImage(video, 0, 0, targetW, targetH);
        const dataUrl = canvas.toDataURL('image/jpeg', 0.78);
        thumbnailCache.set(path, dataUrl);
        finish(dataUrl);
      } catch {
        finish(null);
      }
    };

    const onSeeked = () => drawCurrentFrame();

    const onLoadedData = () => {
      const targetSec =
        Number.isFinite(video.duration) && video.duration > 0.2
          ? Math.min(0.5, video.duration * 0.1)
          : 0;
      if (targetSec > 0.02) {
        video.currentTime = targetSec;
      } else {
        drawCurrentFrame();
      }
    };

    const onError = () => finish(null);

    video.addEventListener('loadeddata', onLoadedData);
    video.addEventListener('seeked', onSeeked);
    video.addEventListener('error', onError);
    video.src = convertFileSrc(path);
  });
}

export function getVideoThumbnail(path: string): Promise<string | null> {
  const cached = thumbnailCache.get(path);
  if (cached) return Promise.resolve(cached);

  const pending = inFlight.get(path);
  if (pending) return pending;

  const task = new Promise<string | null>((resolve) => {
    queueTail = queueTail
      .then(() => extractFrameOnce(path))
      .then((result) => {
        inFlight.delete(path);
        resolve(result);
      })
      .catch(() => {
        inFlight.delete(path);
        resolve(null);
      });
  });

  inFlight.set(path, task);
  return task;
}
