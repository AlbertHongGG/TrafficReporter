import { useEffect, useState } from 'react';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import { useMediaStore } from '../../stores/useMediaStore';
import { notify } from '../notifications/useNotificationStore';
import { VIDEO_EXTENSIONS } from './mediaDialogs';

function isSupportedVideo(path: string): boolean {
  const ext = path.split('.').pop()?.toLowerCase() ?? '';
  return VIDEO_EXTENSIONS.includes(ext);
}

export function useMediaDrop(): boolean {
  const [isDragging, setIsDragging] = useState(false);

  useEffect(() => {
    let mounted = true;
    let unlisten: (() => void) | undefined;

    void getCurrentWebview()
      .onDragDropEvent((event) => {
        if (!mounted) return;
        const payload = event.payload;
        if (payload.type === 'enter' || payload.type === 'over') {
          setIsDragging(true);
        } else if (payload.type === 'leave') {
          setIsDragging(false);
        } else if (payload.type === 'drop') {
          setIsDragging(false);
          const validPaths = payload.paths.filter(isSupportedVideo);
          if (validPaths.length > 0) {
            void useMediaStore.getState().importFiles(validPaths);
          } else if (payload.paths.length > 0) {
            notify.warning('Unsupported file type. Drop MP4, MOV, MKV, AVI, or WEBM videos.');
          }
        }
      })
      .then((fn) => {
        if (mounted) {
          unlisten = fn;
        } else {
          fn();
        }
      });

    return () => {
      mounted = false;
      unlisten?.();
    };
  }, []);

  return isDragging;
}
