import React, { useEffect } from 'react';
import { SegmentedControl } from '../components/ui/SegmentedControl';
import { ExportConsoleWindow } from '../features/export/ExportConsoleWindow';
import { type ExportMode, useExportStore } from '../features/export/useExportStore';
import { TitleBar } from '../features/window/TitleBar';
import { WorkspaceLayout } from '../features/workspace/WorkspaceLayout';

type WindowKind = 'main' | 'export';

const EXPORT_MODE_OPTIONS = [
  { value: 'video', label: 'Video' },
  { value: 'frame', label: 'Frame' },
] as const;

function resolveWindowKind(): WindowKind {
  const param = new URLSearchParams(window.location.search).get('window');
  return param === 'export' ? 'export' : 'main';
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
    document.title = kind === 'export' ? 'Export' : 'TrafficReporter';
  }, [kind]);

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
