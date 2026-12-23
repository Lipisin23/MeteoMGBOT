# MGBot.IoT — Виртуальная метеостанция (Rust Backend + React Frontend)

Проект разделён на две независимые папки:
* **`backend/`** — высокопроизводительный асинхронный сервер на **Rust** (`axum` + `tokio` + `reqwest` + `scraper`), отвечающий за параллельный парсинг погоды, усреднение данных, планировщик отправки в **IoTik** и раздачу статики.
* **`frontend/`** — клиентский интерфейс на **React 19 + TypeScript + Vite**.

---

## 📁 Структура проекта
```text
MeteoMGBOT/
├── backend/                     # Бэкенд (100% Rust)
│   ├── .cargo/config.toml       # Конфиг линковщика (rust-lld + link-self-contained)
│   ├── Cargo.toml
│   ├── config.example.json      # Шаблон конфигурации станции
│   └── src/
│       ├── main.rs              # HTTP API (/api/*), раздача frontend/dist, фоновый воркер
│       ├── config.rs            # Работа с config.json
│       ├── parser.rs            # Параллельный парсер RP5 / Gismeteo / Яндекс + математика
│       └── sender.rs            # Отправка POST-пакетов в panel.iotik.ru и журнал
├── frontend/                    # Фронтенд (React + TypeScript + Vite)
│   ├── package.json
│   ├── vite.config.ts           # Прокси /api -> http://127.0.0.1:5000 для dev-режима
│   └── src/
│       ├── App.tsx
│       ├── api.ts
│       ├── types.ts
│       └── components/          # Header, ActionBar, MetricsHero, SourceCard, HistoryTable, SettingsModal
└── run.bat                      # Сборка (при необходимости) и запуск в один клик
```

---

## ⚙️ Настройка перед первым запуском
1. Скопируйте `backend/config.example.json` в `backend/config.json` (либо запустите `run.bat` — он создаст файл автоматически, а параметры можно задать в веб-интерфейсе через кнопку ⚙️).
2. Укажите в `backend/config.json`:
   * `station_token` — ID/токен вашей станции на `panel.iotik.ru`
   * `station_name` — название станции
   * `city_name`, `city_lat`, `city_lon` — населённый пункт и координаты для расчёта освещённости/УФ
   * `rp5_url`, `gismeteo_url`, `yandex_url` — ссылки на страницы погоды вашего населённого пункта

---

## 🚀 Быстрый запуск (Windows)
Запустите **`run.bat`** двойным кликом:
1. При отсутствии `backend/config.json` скопирует шаблон `backend/config.example.json`.
2. Если `frontend/dist` отсутствует — выполнит `npm install` и `npm run build`.
3. Если `backend/target/release/meteo-backend.exe` отсутствует — выполнит `cargo build --release`.
4. Откроет браузер на **`http://127.0.0.1:5000`** и запустит сервер.

### Режим разработки (опционально)
* **Терминал 1 (Backend):**
  ```bash
  cd backend
  cargo run --release
  ```
* **Терминал 2 (Frontend Vite HMR):**
  ```bash
  cd frontend
  npm run dev
  ```
  Откройте `http://localhost:5173` — запросы `/api/*` автоматически проксируются на Rust-сервер (`127.0.0.1:5000`).

## Лицензия

Проект распространяется под лицензией **MIT** ([LICENSE](LICENSE)) — при использовании кода обязательно сохраняйте указание автора (Lipisin23).
