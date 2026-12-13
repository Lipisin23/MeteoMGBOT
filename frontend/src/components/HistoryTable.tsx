import React from 'react';
import type { SendHistoryItem, SenderStatus } from '../types';

interface HistoryTableProps {
  logs: SendHistoryItem[];
  sender: SenderStatus | null;
}

export const HistoryTable: React.FC<HistoryTableProps> = ({ logs, sender }) => {
  return (
    <section className="logs-section">
      <div className="logs-header">
        <h3>📜 Журнал отправок на panel.iotik.ru</h3>
        <div className="stats-pills">
          <span className="stat-pill success-pill">
            Успешно: <b>{sender?.ok_count ?? 0}</b>
          </span>
          <span className="stat-pill error-pill">
            Ошибок/429: <b>{sender?.err_count ?? 0}</b>
          </span>
        </div>
      </div>

      <div className="table-responsive">
        <table className="logs-table">
          <thead>
            <tr>
              <th>Время</th>
              <th>Статус HTTP</th>
              <th>Отправленный JSON</th>
              <th>Ответ сервера IoTik</th>
            </tr>
          </thead>
          <tbody>
            {logs.length === 0 ? (
              <tr>
                <td colSpan={4} className="empty-row">
                  История пока пуста...
                </td>
              </tr>
            ) : (
              logs.map((item, idx) => {
                let codeClass = 'code-err';
                if (item.code && item.code >= 200 && item.code < 300) {
                  codeClass = 'code-200';
                } else if (item.code === 429) {
                  codeClass = 'code-429';
                }

                const payloadStr = item.payload ? JSON.stringify(item.payload) : '—';
                const respStr = item.response
                  ? typeof item.response === 'object'
                    ? JSON.stringify(item.response)
                    : String(item.response)
                  : item.error || '—';

                return (
                  <tr key={`${item.timestamp}-${idx}`}>
                    <td
                      style={{
                        whiteSpace: 'nowrap',
                        fontFamily: 'var(--font-mono)',
                        fontSize: '12px',
                      }}
                    >
                      {item.timestamp}
                    </td>
                    <td>
                      <span className={`code-pill ${codeClass}`}>
                        {item.code || 'ERR'} {item.ok ? 'OK' : ''}
                      </span>
                    </td>
                    <td>
                      <code style={{ fontSize: '11px', color: '#93c5fd' }}>
                        {payloadStr}
                      </code>
                    </td>
                    <td>
                      <span
                        style={{
                          fontSize: '12px',
                          color: item.ok ? '#34d399' : '#fb7185',
                        }}
                      >
                        {respStr}
                      </span>
                    </td>
                  </tr>
                );
              })
            )}
          </tbody>
        </table>
      </div>
    </section>
  );
};
