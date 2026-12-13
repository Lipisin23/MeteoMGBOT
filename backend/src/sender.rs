use crate::parser::MeteoPayload;
use reqwest::Client;
use serde::Serialize;
use std::collections::VecDeque;
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_HISTORY: usize = 100;

fn unix_now() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

#[derive(Debug, Clone, Serialize)]
pub struct SendHistoryItem {
    pub timestamp: String,
    pub url: String,
    pub code: Option<u16>,
    pub ok: bool,
    pub response: Option<serde_json::Value>,
    pub payload: MeteoPayload,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SendActionResult {
    pub ok: bool,
    pub code: Option<u16>,
    pub message: Option<String>,
    pub retry_after_sec: Option<u64>,
    pub error: Option<String>,
    pub response: Option<serde_json::Value>,
    pub payload: MeteoPayload,
    pub timestamp: Option<String>,
    pub url: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SenderStatus {
    pub last_publish_datetime: String,
    pub last_publish_code: Option<u16>,
    pub last_publish_status: String,
    pub last_error: Option<String>,
    pub ok_count: u64,
    pub err_count: u64,
    pub remaining_cooldown_sec: u64,
}

pub struct IoTikSender {
    pub history: VecDeque<SendHistoryItem>,
    pub last_publish_time: f64,
    pub last_publish_datetime_str: String,
    pub last_publish_code: Option<u16>,
    pub last_publish_status: String,
    pub last_error: Option<String>,
    pub next_allowed_time: f64,
    pub publish_ok_count: u64,
    pub publish_err_count: u64,
}

impl IoTikSender {
    pub fn new() -> Self {
        Self {
            history: VecDeque::with_capacity(MAX_HISTORY),
            last_publish_time: 0.0,
            last_publish_datetime_str: "—".to_string(),
            last_publish_code: None,
            last_publish_status: "idle".to_string(),
            last_error: None,
            next_allowed_time: 0.0,
            publish_ok_count: 0,
            publish_err_count: 0,
        }
    }

    pub fn check_cooldown(&self, force: bool) -> Option<u64> {
        if force {
            return None;
        }
        let now = unix_now();
        if now < self.next_allowed_time {
            Some((self.next_allowed_time - now).ceil() as u64)
        } else {
            None
        }
    }

    pub fn record_result(
        &mut self,
        url: String,
        payload: MeteoPayload,
        status_code: Option<u16>,
        resp_json: Option<serde_json::Value>,
        net_error: Option<String>,
    ) -> SendActionResult {
        let now = unix_now();
        let timestamp = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

        self.last_publish_time = now;
        self.last_publish_datetime_str = timestamp.clone();
        self.last_publish_code = status_code;

        let mut ok = false;
        let mut err_msg: Option<String> = None;
        let mut retry_after_sec: Option<u64> = None;

        match (status_code, net_error) {
            (_, Some(ne)) => {
                self.publish_err_count += 1;
                self.last_publish_status = "error".to_string();
                self.last_error = Some(ne.clone());
                err_msg = Some(ne);
                self.next_allowed_time = now + 30.0;
            }
            (Some(code), None) if (200..300).contains(&code) => {
                ok = true;
                self.publish_ok_count += 1;
                self.last_publish_status = "ok".to_string();
                self.last_error = None;
                self.next_allowed_time = now + 600.0;
            }
            (Some(429), None) => {
                self.publish_err_count += 1;
                self.last_publish_status = "rate_limited".to_string();
                let retry_sec = resp_json
                    .as_ref()
                    .and_then(|v| v.get("retryAfterSec"))
                    .and_then(|v| v.as_u64())
                    .unwrap_or(600);
                retry_after_sec = Some(retry_sec);
                self.next_allowed_time = now + retry_sec as f64;
                let msg = format!("Лимит запросов IoTik (429). Повтор через {retry_sec} сек.");
                self.last_error = Some(msg.clone());
                err_msg = Some(msg);
            }
            (Some(code), None) => {
                self.publish_err_count += 1;
                self.last_publish_status = "error".to_string();
                let resp_str = resp_json
                    .as_ref()
                    .map(|v| v.to_string())
                    .unwrap_or_default();
                let msg = format!("Ошибка HTTP {code}: {resp_str}");
                self.last_error = Some(msg.clone());
                err_msg = Some(msg);
                self.next_allowed_time = now + 30.0;
            }
            (None, None) => {
                self.publish_err_count += 1;
                self.last_publish_status = "error".to_string();
                let msg = "Неизвестная ошибка отправки".to_string();
                self.last_error = Some(msg.clone());
                err_msg = Some(msg);
                self.next_allowed_time = now + 30.0;
            }
        }

        let item = SendHistoryItem {
            timestamp: timestamp.clone(),
            url: url.clone(),
            code: status_code,
            ok,
            response: resp_json.clone(),
            payload: payload.clone(),
            error: err_msg.clone(),
        };

        if self.history.len() >= MAX_HISTORY {
            self.history.pop_back();
        }
        self.history.push_front(item);

        SendActionResult {
            ok,
            code: status_code,
            message: err_msg.clone(),
            retry_after_sec,
            error: err_msg,
            response: resp_json,
            payload,
            timestamp: Some(timestamp),
            url: Some(url),
        }
    }

    pub fn get_status(&self) -> SenderStatus {
        let now = unix_now();
        let remaining = if self.next_allowed_time > now {
            (self.next_allowed_time - now).ceil() as u64
        } else {
            0
        };
        SenderStatus {
            last_publish_datetime: self.last_publish_datetime_str.clone(),
            last_publish_code: self.last_publish_code,
            last_publish_status: self.last_publish_status.clone(),
            last_error: self.last_error.clone(),
            ok_count: self.publish_ok_count,
            err_count: self.publish_err_count,
            remaining_cooldown_sec: remaining,
        }
    }
}

pub async fn post_to_iotik(
    client: &Client,
    cloud_host: &str,
    station_token: &str,
    payload: &MeteoPayload,
) -> (String, Option<u16>, Option<serde_json::Value>, Option<String>) {
    let url = format!(
        "{}/api/cloud/{}/data",
        cloud_host.trim_end_matches('/'),
        station_token
    );

    match client
        .post(&url)
        .header("Content-Type", "application/json")
        .header("User-Agent", "MGBot-IoT-Virtual-Station-Rust/2.1")
        .json(payload)
        .send()
        .await
    {
        Ok(resp) => {
            let code = resp.status().as_u16();
            let text = resp.text().await.unwrap_or_default();
            let val = serde_json::from_str::<serde_json::Value>(&text)
                .unwrap_or_else(|_| serde_json::Value::String(text));
            (url, Some(code), Some(val), None)
        }
        Err(e) => (url, Some(0), None, Some(e.to_string())),
    }
}
