import React, { useEffect, useState } from 'react';
import type { AppConfig } from '../types';

interface SettingsModalProps {
  open: boolean;
  config: AppConfig | null;
  onClose: () => void;
  onSave: (patch: Partial<AppConfig>) => void;
}

export const SettingsModal: React.FC<SettingsModalProps> = ({
  open,
  config,
  onClose,
  onSave,
}) => {
  const [stationToken, setStationToken] = useState('');
  const [stationName, setStationName] = useState('');
  const [cloudHost, setCloudHost] = useState('');
  const [intervalSec, setIntervalSec] = useState(660);
  const [cityName, setCityName] = useState('');
  const [rp5Url, setRp5Url] = useState('');
  const [gisUrl, setGisUrl] = useState('');
  const [yaUrl, setYaUrl] = useState('');

  useEffect(() => {
    if (open && config) {
      setStationToken(config.station_token);
      setStationName(config.station_name);
      setCloudHost(config.cloud_host);
      setIntervalSec(config.publish_interval_sec);
      setCityName(config.city_name);
      setRp5Url(config.rp5_url);
      setGisUrl(config.gismeteo_url);
      setYaUrl(config.yandex_url);
    }
  }, [open, config]);

  if (!open) return null;

  const handleReset = () => {
    setStationToken('YOUR_STATION_TOKEN');
    setStationName('My Weather Station');
    setCloudHost('https://panel.iotik.ru');
    setIntervalSec(660);
    setCityName('Ваш город');
    setRp5Url('https://rp5.ru/');
    setGisUrl('https://www.gismeteo.ru/');
    setYaUrl('https://yandex.ru/pogoda/');
  };

  const handleSave = () => {
    onSave({
      station_token: stationToken.trim(),
      station_name: stationName.trim(),
      cloud_host: cloudHost.trim(),
      publish_interval_sec: Math.max(60, Number(intervalSec) || 660),
      city_name: cityName.trim(),
      rp5_url: rp5Url.trim(),
      gismeteo_url: gisUrl.trim(),
      yandex_url: yaUrl.trim(),
    });
  };

  return (
    <div className="modal-overlay" onClick={onClose}>
      <div className="modal-content" onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <h3>⚙️ Настройки виртуальной метеостанции</h3>
          <button className="modal-close" onClick={onClose}>
            ✕
          </button>
        </div>

        <div className="modal-body">
          <div className="form-group">
            <label>ID Станции (Токен в panel.iotik.ru):</label>
            <input
              type="text"
              className="form-input"
              value={stationToken}
              onChange={(e) => setStationToken(e.target.value)}
            />
            <small>
              Используется в URL: https://panel.iotik.ru/api/cloud/&lt;token&gt;/data
            </small>
          </div>

          <div className="form-group">
            <label>Название метеостанции:</label>
            <input
              type="text"
              className="form-input"
              value={stationName}
              onChange={(e) => setStationName(e.target.value)}
            />
          </div>

          <div className="form-group">
            <label>Адрес сервера IoTik (Cloud Host):</label>
            <input
              type="text"
              className="form-input"
              value={cloudHost}
              onChange={(e) => setCloudHost(e.target.value)}
            />
          </div>

          <div className="form-row">
            <div className="form-group col-6">
              <label>Интервал отправки (секунды):</label>
              <input
                type="number"
                className="form-input"
                min={60}
                step={10}
                value={intervalSec}
                onChange={(e) => setIntervalSec(Number(e.target.value))}
              />
              <small>На free-тарифе лимит 600 с, рекомендуется 660 с</small>
            </div>
            <div className="form-group col-6">
              <label>Населенный пункт:</label>
              <input
                type="text"
                className="form-input"
                value={cityName}
                onChange={(e) => setCityName(e.target.value)}
              />
            </div>
          </div>

          <div className="form-group">
            <label>RP5 URL:</label>
            <input
              type="text"
              className="form-input"
              value={rp5Url}
              onChange={(e) => setRp5Url(e.target.value)}
            />
          </div>

          <div className="form-group">
            <label>Gismeteo URL:</label>
            <input
              type="text"
              className="form-input"
              value={gisUrl}
              onChange={(e) => setGisUrl(e.target.value)}
            />
          </div>

          <div className="form-group">
            <label>Яндекс Погода URL:</label>
            <input
              type="text"
              className="form-input"
              value={yaUrl}
              onChange={(e) => setYaUrl(e.target.value)}
            />
          </div>
        </div>

        <div className="modal-footer">
          <button className="btn btn-secondary" onClick={handleReset}>
            Сбросить по умолчанию
          </button>
          <button className="btn btn-primary" onClick={handleSave}>
            Сохранить изменения
          </button>
        </div>
      </div>
    </div>
  );
};
