import React, { useEffect } from 'react';
import { ExportConsoleWindow } from '../features/export/ExportConsoleWindow';
import { TitleBar } from '../features/window/TitleBar';
import { WorkspaceLayout } from '../features/workspace/WorkspaceLayout';

type WindowKind = 'main' | 'export';

function resolveWindowKind(): WindowKind {
  const param = new URLSearchParams(window.location.search).get('window');
  return param === 'export' ? 'export' : 'main';
}

export const WindowRouter: React.FC = () => {
  const kind = resolveWindowKind();

  useEffect(() => {
    document.title = kind === 'export' ? 'Export Console' : 'TrafficReporter';
  }, [kind]);

  if (kind === 'export') {
    return (
      <div className="app-shell">
        <TitleBar title="Export Console" variant="console" />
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
