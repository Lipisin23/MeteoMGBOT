mod config;
mod parser;
mod sender;

use axum::{
    extract::State,
    http::StatusCode,
    response::{Html, Json},
    routing::{get, post},
    Router,
};
use config::{AppConfig, ConfigPatch};
use parser::{
    aggregate_weather, parse_gismeteo, parse_rp5, parse_yandex, AggregateDetails, MeteoPayload,
    SourceWeather,
};
use reqwest::{header as req_header, Client};
use sender::{post_to_iotik, IoTikSender, SendActionResult, SendHistoryItem, SenderStatus};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tower_http::cors::CorsLayer;
use tower_http::services::{ServeDir, ServeFile};

fn unix_now() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

fn resolve_frontend_dist() -> Option<PathBuf> {
    let candidates = ["frontend/dist", "../frontend/dist", "../../frontend/dist"];
    for c in candidates {
        let p = Path::new(c);
        if p.join("index.html").exists() {
            return Some(p.to_path_buf());
        }
    }
    None
}

#[derive(Debug, Clone, Serialize)]
struct SourcesMap {
    rp5: Option<SourceWeather>,
    gismeteo: Option<SourceWeather>,
    yandex: Option<SourceWeather>,
}

struct InnerState {
    cfg: AppConfig,
    sources: SourcesMap,
    aggregated: Option<MeteoPayload>,
    details: Option<AggregateDetails>,
    last_scrape_time: f64,
    last_scrape_datetime_str: String,
    last_scrape_duration_ms: Option<u128>,
    is_scraping: bool,
    is_sending: bool,
    last_publish_time: f64,
    next_publish_time: f64,
    sender: IoTikSender,
}

#[derive(Clone)]
struct AppState {
    inner: Arc<Mutex<InnerState>>,
    client: Client,
}

#[derive(Serialize)]
struct StatusResponse {
    config: AppConfig,
    sources: SourcesMap,
    aggregated: Option<MeteoPayload>,
    details: Option<AggregateDetails>,
    last_scrape_time: f64,
    last_scrape_datetime: String,
    last_scrape_duration_ms: Option<u128>,
    is_scraping: bool,
    is_sending: bool,
    sender: SenderStatus,
    countdown_sec: u64,
}

#[derive(Deserialize, Default)]
struct SendRequest {
    #[serde(default)]
    force: bool,
}

async fn do_scrape(state: AppState) {
    let cfg = {
        let mut st = state.inner.lock().unwrap();
        if st.is_scraping {
            return;
        }
        st.is_scraping = true;
        st.cfg.clone()
    };

    let started = Instant::now();
    println!(
        "[{}] Начало параллельного парсинга погоды для {}...",
        chrono::Local::now().format("%H:%M:%S"),
        cfg.city_name
    );

    let (rp5_res, gis_res, ya_res) = tokio::join!(
        parse_rp5(&state.client, &cfg.rp5_url),
        parse_gismeteo(&state.client, &cfg.gismeteo_url),
        parse_yandex(&state.client, &cfg.yandex_url),
    );

    let agg_result = aggregate_weather(
        &[&rp5_res, &gis_res, &ya_res],
        cfg.city_lat,
        cfg.city_lon,
    );

    let elapsed_ms = started.elapsed().as_millis();
    let now_unix = unix_now();
    let now_str = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

    {
        let mut st = state.inner.lock().unwrap();
        st.sources.rp5 = Some(rp5_res);
        st.sources.gismeteo = Some(gis_res);
        st.sources.yandex = Some(ya_res);
        match agg_result {
            Some((payload, details)) => {
                println!(
                    "[{}] Парсинг завершен за {} мс. Усредненный результат: {:?}",
                    chrono::Local::now().format("%H:%M:%S"),
                    elapsed_ms,
                    payload
                );
                st.aggregated = Some(payload);
                st.details = Some(details);
            }
            None => {
                println!(
                    "[{}] Парсинг завершен за {} мс: нет доступных источников.",
                    chrono::Local::now().format("%H:%M:%S"),
                    elapsed_ms
                );
            }
        }
        st.last_scrape_time = now_unix;
        st.last_scrape_datetime_str = now_str;
        st.last_scrape_duration_ms = Some(elapsed_ms);
        st.is_scraping = false;
    }
}

async fn do_send(state: AppState, force: bool) -> serde_json::Value {
    let (mut payload_opt, cfg) = {
        let mut st = state.inner.lock().unwrap();
        if st.is_sending {
            return serde_json::json!({
                "ok": false,
                "message": "Отправка уже выполняется"
            });
        }
        st.is_sending = true;
        (st.aggregated.clone(), st.cfg.clone())
    };

    if payload_opt.is_none() {
        do_scrape(state.clone()).await;
        let st = state.inner.lock().unwrap();
        payload_opt = st.aggregated.clone();
    }

    let Some(payload) = payload_opt else {
        let mut st = state.inner.lock().unwrap();
        st.is_sending = false;
        return serde_json::json!({
            "ok": false,
            "message": "Не удалось собрать данные для отправки"
        });
    };

    {
        let st = state.inner.lock().unwrap();
        if let Some(remaining) = st.sender.check_cooldown(force) {
            drop(st);
            let mut st_mut = state.inner.lock().unwrap();
            st_mut.is_sending = false;
            return serde_json::json!({
                "ok": false,
                "code": 429,
                "message": format!("Ограничение частоты запросов (free-тариф IoTik). Подождите еще {remaining} сек."),
                "retry_after_sec": remaining,
                "payload": payload
            });
        }
    }

    println!(
        "[{}] Отправка данных на {} для станции {}...",
        chrono::Local::now().format("%H:%M:%S"),
        cfg.cloud_host,
        cfg.station_token
    );

    let (url, code, resp_json, net_err) =
        post_to_iotik(&state.client, &cfg.cloud_host, &cfg.station_token, &payload).await;

    let res: SendActionResult = {
        let mut st = state.inner.lock().unwrap();
        let res = st.sender.record_result(url, payload, code, resp_json, net_err);

        let now = unix_now();
        st.last_publish_time = now;
        let interval = cfg.publish_interval_sec as f64;

        if res.ok {
            st.next_publish_time = now + interval;
        } else if res.code == Some(429) {
            let retry_sec = res.retry_after_sec.unwrap_or(600) as f64;
            st.next_publish_time = now + retry_sec;
        } else {
            st.next_publish_time = now + 30.0;
        }
        st.is_sending = false;
        res
    };

    println!(
        "[{}] Результат отправки: HTTP {:?}, ok={}",
        chrono::Local::now().format("%H:%M:%S"),
        res.code,
        res.ok
    );

    serde_json::to_value(res).unwrap_or_else(|_| serde_json::json!({"ok": false}))
}

async fn background_worker(state: AppState) {
    tokio::time::sleep(Duration::from_millis(500)).await;
    do_scrape(state.clone()).await;

    let mut ticker = tokio::time::interval(Duration::from_secs(5));
    loop {
        ticker.tick().await;

        let (auto_pub, next_pub, last_pub, last_scrape, interval) = {
            let st = state.inner.lock().unwrap();
            (
                st.cfg.auto_publish,
                st.next_publish_time,
                st.last_publish_time,
                st.last_scrape_time,
                st.cfg.publish_interval_sec as f64,
            )
        };

        let now = unix_now();

        if now - last_scrape >= 180.0 {
            do_scrape(state.clone()).await;
        }

        if auto_pub {
            let due = last_pub == 0.0
                || (next_pub > 0.0 && now >= next_pub)
                || (next_pub == 0.0 && (now - last_pub) >= interval);

            if due {
                do_scrape(state.clone()).await;
                let _ = do_send(state.clone(), false).await;
            }
        }
    }
}

async fn api_status(State(state): State<AppState>) -> Json<StatusResponse> {
    let needs_initial_scrape = {
        let st = state.inner.lock().unwrap();
        st.aggregated.is_none() && !st.is_scraping
    };
    if needs_initial_scrape {
        let st_clone = state.clone();
        tokio::spawn(async move {
            do_scrape(st_clone).await;
        });
    }

    let st = state.inner.lock().unwrap();
    let now = unix_now();
    let interval = st.cfg.publish_interval_sec as f64;
    let countdown = if st.next_publish_time > 0.0 {
        (st.next_publish_time - now).max(0.0) as u64
    } else if st.last_publish_time > 0.0 {
        ((st.last_publish_time + interval) - now).max(0.0) as u64
    } else {
        0
    };

    Json(StatusResponse {
        config: st.cfg.clone(),
        sources: st.sources.clone(),
        aggregated: st.aggregated.clone(),
        details: st.details.clone(),
        last_scrape_time: st.last_scrape_time,
        last_scrape_datetime: st.last_scrape_datetime_str.clone(),
        last_scrape_duration_ms: st.last_scrape_duration_ms,
        is_scraping: st.is_scraping,
        is_sending: st.is_sending,
        sender: st.sender.get_status(),
        countdown_sec: countdown,
    })
}

async fn api_refresh(State(state): State<AppState>) -> Json<serde_json::Value> {
    let st_clone = state.clone();
    tokio::spawn(async move {
        do_scrape(st_clone).await;
    });
    Json(serde_json::json!({
        "ok": true,
        "message": "Параллельный парсинг запущен в фоновом режиме"
    }))
}

async fn api_send(
    State(state): State<AppState>,
    payload: Option<Json<SendRequest>>,
) -> Json<serde_json::Value> {
    let force = payload.map(|p| p.force).unwrap_or(false);
    let res = do_send(state, force).await;
    Json(res)
}

async fn api_get_config(State(state): State<AppState>) -> Json<AppConfig> {
    let st = state.inner.lock().unwrap();
    Json(st.cfg.clone())
}

async fn api_post_config(
    State(state): State<AppState>,
    Json(patch): Json<ConfigPatch>,
) -> Json<serde_json::Value> {
    let updated_cfg = {
        let mut st = state.inner.lock().unwrap();
        st.cfg.apply_patch(patch);
        config::save_config(&st.cfg);
        st.cfg.clone()
    };
    Json(serde_json::json!({
        "ok": true,
        "config": updated_cfg
    }))
}

async fn api_history(State(state): State<AppState>) -> Json<Vec<SendHistoryItem>> {
    let st = state.inner.lock().unwrap();
    let list: Vec<SendHistoryItem> = st.sender.history.iter().cloned().collect();
    Json(list)
}

async fn fallback_missing_frontend() -> (StatusCode, Html<&'static str>) {
    (
        StatusCode::OK,
        Html(
            "<html><body style='background:#0a0d14;color:#f0f4fc;font-family:sans-serif;padding:40px;'>\
            <h2>MGBot.IoT Rust Backend активен</h2>\
            <p>Сборка React-фронтенда <code>frontend/dist</code> не найдена. Выполните <code>npm run build</code> в папке <code>frontend</code> или запустите <code>run.bat</code>.</p>\
            </body></html>",
        ),
    )
}

fn build_http_client() -> Client {
    let mut headers = req_header::HeaderMap::new();
    headers.insert(
        req_header::USER_AGENT,
        req_header::HeaderValue::from_static(
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36",
        ),
    );
    headers.insert(
        req_header::ACCEPT_LANGUAGE,
        req_header::HeaderValue::from_static("ru-RU,ru;q=0.9,en;q=0.8"),
    );
    headers.insert(
        req_header::ACCEPT,
        req_header::HeaderValue::from_static(
            "text/html,application/xhtml+xml,application/xml;q=0.9,image/webp,*/*;q=0.8",
        ),
    );

    Client::builder()
        .default_headers(headers)
        .timeout(Duration::from_secs(12))
        .connect_timeout(Duration::from_secs(8))
        .pool_max_idle_per_host(6)
        .build()
        .expect("Failed to initialize HTTP client")
}

#[tokio::main]
async fn main() {
    let cfg = config::load_config();
    let host = cfg.host.clone();
    let port = cfg.port;
    let station_name = cfg.station_name.clone();
    let station_token = cfg.station_token.clone();

    let state = AppState {
        inner: Arc::new(Mutex::new(InnerState {
            cfg,
            sources: SourcesMap {
                rp5: None,
                gismeteo: None,
                yandex: None,
            },
            aggregated: None,
            details: None,
            last_scrape_time: 0.0,
            last_scrape_datetime_str: "—".to_string(),
            last_scrape_duration_ms: None,
            is_scraping: false,
            is_sending: false,
            last_publish_time: 0.0,
            next_publish_time: 0.0,
            sender: IoTikSender::new(),
        })),
        client: build_http_client(),
    };

    tokio::spawn(background_worker(state.clone()));

    let api_router = Router::new()
        .route("/api/status", get(api_status))
        .route("/api/refresh", post(api_refresh))
        .route("/api/send", post(api_send))
        .route("/api/config", get(api_get_config).post(api_post_config))
        .route("/api/history", get(api_history))
        .with_state(state);

    let app = if let Some(dist_dir) = resolve_frontend_dist() {
        println!(" React frontend подключен из: {}", dist_dir.display());
        let index_file = dist_dir.join("index.html");
        let serve_dir = ServeDir::new(&dist_dir).not_found_service(ServeFile::new(index_file));
        api_router.fallback_service(serve_dir)
    } else {
        println!(" [!] Папка frontend/dist не найдена — отдаётся только API (/api/*)");
        api_router.fallback(fallback_missing_frontend)
    }
    .layer(CorsLayer::permissive());

    let addr_str = format!("{host}:{port}");
    let addr: SocketAddr = addr_str
        .parse()
        .unwrap_or_else(|_| SocketAddr::from(([127, 0, 0, 1], port)));

    println!("\n==================================================================");
    println!(" Метеостанция MGBot.IoT Virtual Station (Rust Backend + React UI)");
    println!(" Станция:  {station_name}");
    println!(" ID/Токен: {station_token}");
    println!(" Локальный веб-интерфейс: http://127.0.0.1:{port}");
    println!("==================================================================\n");

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Не удалось привязать локальный порт");

    axum::serve(listener, app)
        .await
        .expect("Ошибка работы HTTP-сервера");
}
