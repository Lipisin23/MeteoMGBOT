import { useCallback, useEffect, useRef, useState } from 'react';
import {
  fetchHistory,
  fetchStatus,
  sendToCloud,
  triggerRefresh,
  updateConfig,
} from './api';
import { ActionBar } from './components/ActionBar';
import { Header } from './components/Header';
import { HistoryTable } from './components/HistoryTable';
import { MetricsHero } from './components/MetricsHero';
import { SettingsModal } from './components/SettingsModal';
import { SourceCard } from './components/SourceCard';
import type { AppConfig, SendHistoryItem, StatusResponse } from './types';

export default function App() {
  const [status, setStatus] = useState<StatusResponse | null>(null);
  const [history, setHistory] = useState<SendHistoryItem[]>([]);
  const [remainingSeconds, setRemainingSeconds] = useState(0);
  const [connectionError, setConnectionError] = useState(false);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [toastMsg, setToastMsg] = useState<string | null>(null);
  const toastTimerRef = useRef<number | null>(null);

  const showToast = useCallback((message: string, duration = 3000) => {
    setToastMsg(message);
    if (toastTimerRef.current !== null) {
      window.clearTimeout(toastTimerRef.current);
    }
    toastTimerRef.current = window.setTimeout(() => {
      setToastMsg(null);
    }, duration);
  }, []);

  const loadStatus = useCallback(async () => {
    try {
      const data = await fetchStatus();
      setStatus(data);
      setRemainingSeconds(data.countdown_sec || 0);
      setConnectionError(false);
    } catch {
      setConnectionError(true);
    }
  }, []);

  const loadHistory = useCallback(async () => {
    try {
      const logs = await fetchHistory();
      setHistory(logs);
    } catch {
      // ignore transient errors
    }
  }, []);

  useEffect(() => {
    loadStatus();
    loadHistory();

    const statusPoll = window.setInterval(loadStatus, 3000);
    const historyPoll = window.setInterval(loadHistory, 6000);
    const countdownTick = window.setInterval(() => {
      setRemainingSeconds((prev) => (prev > 0 ? prev - 1 : 0));
    }, 1000);

    return () => {
      window.clearInterval(statusPoll);
      window.clearInterval(historyPoll);
      window.clearInterval(countdownTick);
    };
  }, [loadStatus, loadHistory]);

  const handleRefresh = async () => {
    showToast('Запущен параллельный парсинг с RP5, Gismeteo и Яндекс...');
    try {
      await triggerRefresh();
      window.setTimeout(loadStatus, 900);
    } catch {
      showToast('Ошибка при вызове парсинга');
    }
  };

  const handleSend = async (force: boolean) => {
    if (
      force &&
      !window.confirm(
        'Вы уверены? Free-тариф IoTik принимает данные не чаще раза в 10 минут (600 с). Принудительная отправка может вернуть 429.',
      )
    ) {
      return;
    }
    showToast(force ? 'Принудительная отправка...' : 'Отправка пакета в panel.iotik.ru...');
    try {
      const data = await sendToCloud(force);
      if (data.ok) {
        showToast('Успешно отправлено в panel.iotik.ru! (200 OK)');
      } else {
        showToast(`Отклонено (${data.code ?? 'ERR'}): ${data.message || data.error}`);
      }
      await Promise.all([loadStatus(), loadHistory()]);
    } catch {
      showToast('Ошибка отправки запроса');
    }
  };

  const handleToggleAutoPublish = async (checked: boolean) => {
    try {
      await updateConfig({ auto_publish: checked });
      showToast(`Авто-отправка ${checked ? 'включена' : 'приостановлена'}`);
      await loadStatus();
    } catch {
      showToast('Не удалось сохранить настройку');
    }
  };

  const handleSaveSettings = async (patch: Partial<AppConfig>) => {
    try {
      const res = await updateConfig(patch);
      if (res.ok) {
        showToast('Настройки успешно сохранены!');
        setSettingsOpen(false);
        await loadStatus();
      }
    } catch {
      showToast('Ошибка сохранения настроек');
    }
  };

  const handleCopyToken = () => {
    const token = status?.config.station_token;
    if (token) {
      navigator.clipboard.writeText(token);
      showToast('ID станции скопирован в буфер обмена!');
    }
  };

  const handleCopyJson = (text: string) => {
    navigator.clipboard.writeText(text);
    showToast('JSON скопирован в буфер обмена!');
  };

  return (
    <div className="app-container">
      <Header
        config={status?.config ?? null}
        remainingSeconds={remainingSeconds}
        onCopyToken={handleCopyToken}
        onOpenSettings={() => setSettingsOpen(true)}
      />

      <ActionBar
        status={status}
        connectionError={connectionError}
        onRefresh={handleRefresh}
        onSend={() => handleSend(false)}
        onForceSend={() => handleSend(true)}
        onToggleAutoPublish={handleToggleAutoPublish}
      />

      <MetricsHero
        aggregated={status?.aggregated ?? null}
        details={status?.details ?? null}
        scrapeDurationMs={status?.last_scrape_duration_ms ?? null}
        onCopyJson={handleCopyJson}
      />

      <section className="sources-section">
        <h3 className="section-title">
          🔍 Исходные данные с погодных платформ
        </h3>

        <div className="sources-grid">
          <SourceCard
            pillText="RP5.ru"
            pillClass="rp5-pill"
            title="Расписание Погоды"
            defaultUrl="https://rp5.ru/"
            linkLabel="Открыть на RP5"
            data={status?.sources.rp5 ?? null}
          />
          <SourceCard
            pillText="Gismeteo"
            pillClass="gis-pill"
            title="Гисметео"
            defaultUrl="https://www.gismeteo.ru/"
            linkLabel="Открыть на Gismeteo"
            data={status?.sources.gismeteo ?? null}
          />
          <SourceCard
            pillText="Яндекс"
            pillClass="yandex-pill"
            title="Яндекс Погода"
            defaultUrl="https://yandex.ru/pogoda/"
            linkLabel="Открыть на Яндекс"
            data={status?.sources.yandex ?? null}
          />
        </div>
      </section>

      <HistoryTable logs={history} sender={status?.sender ?? null} />

      <SettingsModal
        open={settingsOpen}
        config={status?.config ?? null}
        onClose={() => setSettingsOpen(false)}
        onSave={handleSaveSettings}
      />

      <div className={`toast ${toastMsg ? 'show' : ''}`}>{toastMsg}</div>
    </div>
  );
}
