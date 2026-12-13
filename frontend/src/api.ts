import type { AppConfig, SendActionResult, SendHistoryItem, StatusResponse } from './types';

export async function fetchStatus(): Promise<StatusResponse> {
  const res = await fetch('/api/status');
  if (!res.ok) {
    throw new Error(`HTTP ${res.status}`);
  }
  return res.json();
}

export async function fetchHistory(): Promise<SendHistoryItem[]> {
  const res = await fetch('/api/history');
  if (!res.ok) {
    throw new Error(`HTTP ${res.status}`);
  }
  return res.json();
}

export async function triggerRefresh(): Promise<{ ok: boolean; message: string }> {
  const res = await fetch('/api/refresh', { method: 'POST' });
  return res.json();
}

export async function sendToCloud(force: boolean): Promise<SendActionResult> {
  const res = await fetch('/api/send', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ force }),
  });
  return res.json();
}

export async function updateConfig(
  patch: Partial<AppConfig>,
): Promise<{ ok: boolean; config: AppConfig }> {
  const res = await fetch('/api/config', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(patch),
  });
  return res.json();
}
