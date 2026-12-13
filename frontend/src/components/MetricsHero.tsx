import React from 'react';
import type { AggregateDetails, MeteoPayload } from '../types';

interface MetricsHeroProps {
  aggregated: MeteoPayload | null;
  details: AggregateDetails | null;
  scrapeDurationMs: number | null;
  onCopyJson: (text: string) => void;
}

export const MetricsHero: React.FC<MetricsHeroProps> = ({
  aggregated,
  details,
  scrapeDurationMs,
  onCopyJson,
}) => {
  const jsonText = aggregated
    ? JSON.stringify(aggregated, null, 2)
    : '{ "загрузка": "..." }';

  const tempDisplay = aggregated
    ? `${aggregated.temperature > 0 ? '+' : ''}${aggregated.temperature}`
    : '--';

  const pressureMmDisplay = aggregated
    ? `${details?.pressure_mm ?? Math.round(aggregated.pressure / 1.33322)} мм рт. ст.`
    : '-- мм рт. ст.';

  const windDirDeg = aggregated?.wind_direction ?? 0;
  const windDirLabel = aggregated
    ? `${aggregated.wind_direction}° (${details?.wind_dir_name ?? '—'})`
    : '--° (—)';

  return (
    <section className="hero-section">
      <div className="hero-header">
        <div>
          <h2>📊 Усредненные данные для отправки в облако</h2>
          <p className="subtitle">
            Результат параллельного парсинга и слияния данных с RP5, Gismeteo и Яндекс Погоды
          </p>
        </div>
        <div className="hero-badges">
          <span
            className="perf-badge"
            title="Время параллельного парсинга всех 3 сайтов"
          >
            ⚡ {scrapeDurationMs !== null ? `${scrapeDurationMs} мс` : '-- мс'}
          </span>
          <div className="source-count-badge">
            Источников учтено: {details?.sources_count ?? 0}/3
          </div>
        </div>
      </div>

      <div className="metrics-grid">
        <div className="metric-card">
          <div className="metric-icon">🌡️</div>
          <div className="metric-info">
            <span className="metric-label">Температура</span>
            <div className="metric-value-wrap">
              <span className="metric-value">{tempDisplay}</span>
              <span className="metric-unit">°C</span>
            </div>
            <span className="metric-sub">MGS-THP80 (t)</span>
          </div>
        </div>

        <div className="metric-card">
          <div className="metric-icon">💧</div>
          <div className="metric-info">
            <span className="metric-label">Влажность</span>
            <div className="metric-value-wrap">
              <span className="metric-value">{aggregated?.humidity ?? '--'}</span>
              <span className="metric-unit">%</span>
            </div>
            <span className="metric-sub">MGS-THP80 (hum)</span>
          </div>
        </div>

        <div className="metric-card">
          <div className="metric-icon">🧭</div>
          <div className="metric-info">
            <span className="metric-label">Давление</span>
            <div className="metric-value-wrap">
              <span className="metric-value">{aggregated?.pressure ?? '--'}</span>
              <span className="metric-unit">гПа</span>
            </div>
            <span className="metric-sub">{pressureMmDisplay}</span>
          </div>
        </div>

        <div className="metric-card">
          <div className="wind-rose-wrapper">
            <div className="compass">
              <div
                className="compass-arrow"
                style={{ transform: `rotate(${windDirDeg}deg)` }}
              />
            </div>
          </div>
          <div className="metric-info">
            <span className="metric-label">Ветер (Скорость и курс)</span>
            <div className="metric-value-wrap">
              <span className="metric-value">{aggregated?.wind_speed ?? '--'}</span>
              <span className="metric-unit">м/с</span>
            </div>
            <span className="metric-sub">{windDirLabel}</span>
          </div>
        </div>

        <div className="metric-card">
          <div className="metric-icon">🌧️</div>
          <div className="metric-info">
            <span className="metric-label">Осадки</span>
            <div className="metric-value-wrap">
              <span className="metric-value">{aggregated?.rain ?? '--'}</span>
              <span className="metric-unit">мм</span>
            </div>
            <span className="metric-sub">Опрокидывающийся ковш</span>
          </div>
        </div>

        <div className="metric-card">
          <div className="metric-icon">💡</div>
          <div className="metric-info">
            <span className="metric-label">Освещенность</span>
            <div className="metric-value-wrap">
              <span className="metric-value">{aggregated?.light ?? '--'}</span>
              <span className="metric-unit">лк</span>
            </div>
            <span className="metric-sub">MGS-L75 (Solar angle)</span>
          </div>
        </div>

        <div className="metric-card">
          <div className="metric-icon">☀️</div>
          <div className="metric-info">
            <span className="metric-label">УФ-индекс</span>
            <div className="metric-value-wrap">
              <span className="metric-value">{aggregated?.uv ?? '--'}</span>
              <span className="metric-unit">UV</span>
            </div>
            <span className="metric-sub">MGS-GUVA / MGS-UV60</span>
          </div>
        </div>
      </div>

      <div className="payload-preview-box">
        <div className="payload-header">
          <span>📡 Формат JSON пакета (payload) для https://panel.iotik.ru:</span>
          <button
            className="btn btn-sm btn-outline"
            onClick={() => onCopyJson(jsonText)}
          >
            📋 Копировать JSON
          </button>
        </div>
        <pre className="json-code">{jsonText}</pre>
      </div>
    </section>
  );
};
