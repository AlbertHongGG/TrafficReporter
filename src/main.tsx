import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { WindowRouter } from './app/WindowRouter';
import { AppErrorBoundary } from './components/ui/AppErrorBoundary';
import { NotificationHost } from './features/notifications/NotificationHost';
import './styles/tokens.css';
import './styles/global.css';

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <AppErrorBoundary>
      <NotificationHost />
      <WindowRouter />
    </AppErrorBoundary>
  </StrictMode>,
);
