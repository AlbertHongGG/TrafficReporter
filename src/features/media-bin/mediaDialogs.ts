import { open } from '@tauri-apps/plugin-dialog';
import { useMediaStore } from '../../stores/useMediaStore';

export const VIDEO_EXTENSIONS = ['mp4', 'mov', 'avi', 'mkv', 'webm', 'ts', 'mts', 'm2ts'];

export async function openImportVideoDialog(): Promise<void> {
  const selected = await open({
    multiple: true,
    filters: [{ name: 'Videos', extensions: VIDEO_EXTENSIONS }],
  });
  if (!selected) return;
  const paths = Array.isArray(selected) ? selected : [selected];
  await useMediaStore.getState().importFiles(paths);
}

export async function openRelinkVideoDialog(fileId: string): Promise<void> {
  const selected = await open({
    multiple: false,
    filters: [{ name: 'Videos', extensions: VIDEO_EXTENSIONS }],
  });
  if (!selected || Array.isArray(selected)) return;
  await useMediaStore.getState().relinkFile(fileId, selected);
}
