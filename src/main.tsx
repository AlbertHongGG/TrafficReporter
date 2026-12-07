import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { AppErrorBoundary } from './components/ui/AppErrorBoundary';
import { NotificationHost } from './features/notifications/NotificationHost';
import { TitleBar } from './features/window/TitleBar';
import { WorkspaceLayout } from './features/workspace/WorkspaceLayout';
import './styles/tokens.css';
import './styles/global.css';

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <AppErrorBoundary>
      <div className="app-shell">
        <TitleBar />
        <NotificationHost />
        <div className="app-main">
          <WorkspaceLayout />
        </div>
      </div>
    </AppErrorBoundary>
  </StrictMode>,
);
