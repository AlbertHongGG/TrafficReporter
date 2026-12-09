import React, { useEffect } from 'react';
import { SegmentedControl } from '../components/ui/SegmentedControl';
import { AiConsoleWindow } from '../features/ai/AiConsoleWindow';
import { ExportConsoleWindow } from '../features/export/ExportConsoleWindow';
import { type ExportMode, useExportStore } from '../features/export/useExportStore';
import { PlateConsoleWindow } from '../features/lpr/PlateConsoleWindow';
import { TitleBar } from '../features/window/TitleBar';
import { WorkspaceLayout } from '../features/workspace/WorkspaceLayout';

type WindowKind = 'main' | 'export' | 'plate' | 'ai';

const EXPORT_MODE_OPTIONS = [
  { value: 'video', label: 'Video' },
  { value: 'frame', label: 'Frame' },
] as const;

function resolveWindowKind(): WindowKind {
  const param = new URLSearchParams(window.location.search).get('window');
  if (param === 'export') return 'export';
  if (param === 'plate') return 'plate';
  if (param === 'ai') return 'ai';
  return 'main';
}

const ExportHeaderSwitcher: React.FC = () => {
  const mode = useExportStore((s) => s.mode);
  const status = useExportStore((s) => s.status);
  const setMode = useExportStore((s) => s.setMode);

  return (
    <SegmentedControl<ExportMode>
      size="compact"
      disabled={status === 'running'}
      options={EXPORT_MODE_OPTIONS}
      value={mode}
      onChange={setMode}
      ariaLabel="Export mode"
    />
  );
};

export const WindowRouter: React.FC = () => {
  const kind = resolveWindowKind();

  useEffect(() => {
    if (kind === 'export') {
      document.title = 'Export';
    } else if (kind === 'plate') {
      document.title = 'Plate Recognition';
    } else if (kind === 'ai') {
      document.title = 'AI Evidence';
    } else {
      document.title = 'TrafficReporter';
    }
  }, [kind]);

  if (kind === 'ai') {
    return <AiConsoleWindow />;
  }

  if (kind === 'plate') {
    return <PlateConsoleWindow />;
  }

  if (kind === 'export') {
    return (
      <div className="app-shell">
        <TitleBar title="Export" variant="console" centerSlot={<ExportHeaderSwitcher />} />
        <div className="app-main">
          <ExportConsoleWindow />
        </div>
      </div>
    );
  }

  return (
    <div className="app-shell">
      <TitleBar title="TrafficReporter" variant="main" />
      <div className="app-main">
        <WorkspaceLayout />
      </div>
    </div>
  );
};
