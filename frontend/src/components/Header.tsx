import React from 'react';
import type { AppConfig } from '../types';

interface HeaderProps {
  config: AppConfig | null;
  remainingSeconds: number;
  onCopyToken: () => void;
  onOpenSettings: () => void;
}

function formatTime(seconds: number): string {
  if (seconds <= 0) return '00:00';
  const m = Math.floor(seconds / 60);
  const s = seconds % 60;
  return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
}

export const Header: React.FC<HeaderProps> = ({
  config,
  remainingSeconds,
  onCopyToken,
  onOpenSettings,
}) => {
  const token = config?.station_token ?? '';
  const shortToken = token.length > 14 ? `${token.slice(0, 6)}...${token.slice(-4)}` : token || '—';

  return (
    <header className="main-header">
      <div className="header-left">
        <div className="station-logo">
          <span className="logo-icon">📡</span>
          <div>
            <div className="logo-title">
              MGBot.IoT
              <span className="badge badge-accent">Virtual Station</span>
              <span className="badge badge-rust">🦀 Rust Core</span>
              <span className="badge badge-react">⚛️ React</span>
            </div>
            <div className="station-name-display">
              {config?.station_name ?? 'My Weather Station'}
            </div>
          </div>
        </div>
      </div>

      <div className="header-center">
        <div className="location-badge">
          <span className="loc-pin">📍</span>
          <span>{config?.city_name ?? 'Населённый пункт не указан'}</span>
        </div>
        <div className="timer-box">
          <span className="timer-label">Следующая отправка через:</span>
          <span className="timer-value">{formatTime(remainingSeconds)}</span>
        </div>
      </div>

      <div className="header-right">
        <div
          className="token-chip"
          title="Нажмите, чтобы скопировать ID станции"
          onClick={onCopyToken}
        >
          <span className="token-label">ID:</span>
          <code>{shortToken}</code>
          <span className="copy-icon">📋</span>
        </div>
        <button
          className="btn btn-secondary btn-icon"
          title="Настройки"
          onClick={onOpenSettings}
        >
          ⚙️
        </button>
      </div>
    </header>
  );
};
