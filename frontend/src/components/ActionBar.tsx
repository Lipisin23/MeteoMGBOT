import React from 'react';
import type { StatusResponse } from '../types';

interface ActionBarProps {
  status: StatusResponse | null;
  connectionError: boolean;
  onRefresh: () => void;
  onSend: () => void;
  onForceSend: () => void;
  onToggleAutoPublish: (checked: boolean) => void;
}

export const ActionBar: React.FC<ActionBarProps> = ({
  status,
  connectionError,
  onRefresh,
  onSend,
  onForceSend,
  onToggleAutoPublish,
}) => {
  const isScraping = Boolean(status?.is_scraping);
  const isSending = Boolean(status?.is_sending);
  const autoPublish = status?.config.auto_publish ?? true;
  const interval = status?.config.publish_interval_sec ?? 660;

  let dotClass = 'dot';
  let statusText = 'Синхронизация...';

  if (connectionError) {
    dotClass = 'dot error';
    statusText = 'Ошибка связи с Rust-сервером';
  } else if (isScraping) {
    dotClass = 'dot loading';
    statusText = 'Параллельный парсинг источников...';
  } else if (isSending) {
    dotClass = 'dot loading';
    statusText = 'Отправка в IoTik...';
  } else if (status?.sender.last_publish_status === 'rate_limited') {
    dotClass = 'dot loading';
    statusText = `Кулдаун IoTik (${status.sender.remaining_cooldown_sec}с)`;
  } else if (status?.sender.last_publish_status === 'error') {
    dotClass = 'dot error';
    statusText = `Ошибка: ${status.sender.last_error ?? 'HTTP Error'}`;
  } else if (status) {
    dotClass = 'dot';
    statusText = `Активно • Обновлено в ${status.last_scrape_datetime || '—'}`;
  }

  return (
    <div className="action-bar">
      <div className="action-buttons">
        <button className="btn btn-primary" onClick={onRefresh} disabled={isScraping}>
          {isScraping && <span className="btn-spinner" />}
          <span>🔄 Спарсить с сайтов</span>
        </button>

        <button className="btn btn-accent" onClick={onSend} disabled={isSending}>
          {isSending && <span className="btn-spinner" />}
          <span>🚀 Отправить в IoTik сейчас</span>
        </button>

        <button
          className="btn btn-warning"
          title="Игнорировать внутренний кулдаун"
          onClick={onForceSend}
          disabled={isSending}
        >
          ⚡ Отправить принудительно
        </button>
      </div>

      <div className="action-status">
        <div className="status-indicator">
          <span className={dotClass} />
          <span>{statusText}</span>
        </div>

        <div className="toggle-container">
          <label className="switch">
            <input
              type="checkbox"
              checked={autoPublish}
              onChange={(e) => onToggleAutoPublish(e.target.checked)}
            />
            <span className="slider round" />
          </label>
          <span className="switch-label">Авто-отправка ({interval} с)</span>
        </div>
      </div>
    </div>
  );
};
