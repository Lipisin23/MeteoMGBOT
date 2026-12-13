import React from 'react';
import type { SourceWeather } from '../types';

interface SourceCardProps {
  pillText: string;
  pillClass: string;
  title: string;
  defaultUrl: string;
  linkLabel: string;
  data: SourceWeather | null;
}

export const SourceCard: React.FC<SourceCardProps> = ({
  pillText,
  pillClass,
  title,
  defaultUrl,
  linkLabel,
  data,
}) => {
  const isOk = data?.status === 'ok';

  return (
    <div className="source-card">
      <div className="source-card-header">
        <div className="source-title-group">
          <span className={`source-pill ${pillClass}`}>{pillText}</span>
          <h4>{title}</h4>
        </div>
        <span className={`status-badge ${isOk ? 'status-ok' : 'status-err'}`}>
          {!data
            ? 'Ожидание...'
            : isOk
              ? 'Данные получены'
              : `Ошибка: ${data.error ?? 'Недоступен'}`}
        </span>
      </div>

      <div className="source-weather-details">
        <div className="detail-row">
          <span className="lbl">Температура:</span>
          <strong className="val">
            {isOk && data.temperature !== null
              ? `${data.temperature > 0 ? '+' : ''}${data.temperature} °C`
              : '—'}
          </strong>
        </div>
        <div className="detail-row">
          <span className="lbl">Влажность:</span>
          <strong className="val">
            {isOk && data.humidity !== null ? `${data.humidity} %` : '—'}
          </strong>
        </div>
        <div className="detail-row">
          <span className="lbl">Давление:</span>
          <strong className="val">
            {isOk
              ? `${data.pressure_mm ?? '—'} мм / ${data.pressure_hpa ?? '—'} гПа`
              : '—'}
          </strong>
        </div>
        <div className="detail-row">
          <span className="lbl">Ветер:</span>
          <strong className="val">
            {isOk && data.wind_speed !== null
              ? `${data.wind_speed} м/с (${data.wind_dir_name || '—'})`
              : '—'}
          </strong>
        </div>
        <div className="detail-row">
          <span className="lbl">Осадки:</span>
          <strong className="val">
            {isOk ? `${data.rain ?? 0} мм` : '—'}
          </strong>
        </div>
      </div>

      <div className="source-cond-box">
        {!data ? '--' : isOk ? data.condition || 'Норма' : 'Сбой парсинга страницы'}
      </div>

      <div className="source-footer">
        <a
          href={data?.url || defaultUrl}
          target="_blank"
          rel="noreferrer"
          className="source-link"
        >
          {linkLabel} ↗
        </a>
      </div>
    </div>
  );
};
