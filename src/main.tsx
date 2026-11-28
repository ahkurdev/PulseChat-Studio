import React from 'react';
import ReactDOM from 'react-dom/client';
import '@/styles/studio.css';
import { DashboardApp } from './windows/dashboard/DashboardApp';

ReactDOM.createRoot(document.getElementById('root') as HTMLElement).render(
  <React.StrictMode>
    <DashboardApp />
  </React.StrictMode>,
);
