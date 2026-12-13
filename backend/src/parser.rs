use chrono::{Datelike, Timelike, Utc};
use regex::Regex;
use reqwest::Client;
use scraper::{ElementRef, Html, Selector};
use serde::Serialize;
use std::sync::LazyLock;

#[derive(Debug, Clone, Serialize)]
pub struct SourceWeather {
    pub source: String,
    pub name: String,
    pub url: String,
    pub temperature: Option<f64>,
    pub humidity: Option<f64>,
    pub pressure_mm: Option<f64>,
    pub pressure_hpa: Option<f64>,
    pub wind_speed: Option<f64>,
    pub wind_direction: Option<f64>,
    pub wind_dir_name: String,
    pub rain: Option<f64>,
    pub condition: String,
    pub updated_at: String,
    pub status: String,
    pub error: Option<String>,
}

impl SourceWeather {
    fn new(source: &str, name: &str, url: &str, default_cond: &str) -> Self {
        Self {
            source: source.to_string(),
            name: name.to_string(),
            url: url.to_string(),
            temperature: None,
            humidity: None,
            pressure_mm: None,
            pressure_hpa: None,
            wind_speed: None,
            wind_direction: None,
            wind_dir_name: "—".to_string(),
            rain: Some(0.0),
            condition: default_cond.to_string(),
            updated_at: chrono::Local::now().format("%H:%M:%S").to_string(),
            status: "ok".to_string(),
            error: None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct MeteoPayload {
    pub temperature: f64,
    pub humidity: i64,
    pub pressure: i64,
    pub wind_speed: f64,
    pub wind_direction: f64,
    pub rain: f64,
    pub light: i64,
    pub uv: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct AggregateDetails {
    pub sources_count: usize,
    pub sources_names: Vec<String>,
    pub pressure_mm: f64,
    pub wind_dir_name: String,
    pub calculated_at: String,
}

const WIND_DIR_PAIRS: &[(&str, f64)] = &[
    ("северо-восточный", 45.0),
    ("северо-востока", 45.0),
    ("северо-восток", 45.0),
    ("северо-западный", 315.0),
    ("северо-запада", 315.0),
    ("северо-запад", 315.0),
    ("юго-восточный", 135.0),
    ("юго-востока", 135.0),
    ("юго-восток", 135.0),
    ("юго-западный", 225.0),
    ("юго-запада", 225.0),
    ("юго-запад", 225.0),
    ("переменный", 0.0),
    ("восточный", 90.0),
    ("западный", 270.0),
    ("северный", 0.0),
    ("востока", 90.0),
    ("восток", 90.0),
    ("запада", 270.0),
    ("запад", 270.0),
    ("севера", 0.0),
    ("север", 0.0),
    ("южный", 180.0),
    ("штиль", 0.0),
    ("calm", 0.0),
    ("юга", 180.0),
    ("юг", 180.0),
    ("ссв", 22.5),
    ("всв", 67.5),
    ("вюв", 112.5),
    ("ююв", 157.5),
    ("ююз", 202.5),
    ("зюз", 247.5),
    ("зсз", 292.5),
    ("ссз", 337.5),
    ("nne", 22.5),
    ("ene", 67.5),
    ("ese", 112.5),
    ("sse", 157.5),
    ("ssw", 202.5),
    ("wsw", 247.5),
    ("wnw", 292.5),
    ("nnw", 337.5),
    ("св", 45.0),
    ("юв", 135.0),
    ("юз", 225.0),
    ("сз", 315.0),
    ("ne", 45.0),
    ("se", 135.0),
    ("sw", 225.0),
    ("nw", 315.0),
    ("с", 0.0),
    ("в", 90.0),
    ("ю", 180.0),
    ("з", 270.0),
    ("n", 0.0),
    ("e", 90.0),
    ("s", 180.0),
    ("w", 270.0),
];

pub fn deg_to_dir_name(deg: Option<f64>) -> String {
    let Some(d) = deg else {
        return "—".to_string();
    };
    let d = d.rem_euclid(360.0);
    let names = [
        (0.0, "С"),
        (22.5, "ССВ"),
        (45.0, "СВ"),
        (67.5, "ВСВ"),
        (90.0, "В"),
        (112.5, "ВЮВ"),
        (135.0, "ЮВ"),
        (157.5, "ЮЮВ"),
        (180.0, "Ю"),
        (202.5, "ЮЮЗ"),
        (225.0, "ЮЗ"),
        (247.5, "ЗЮЗ"),
        (270.0, "З"),
        (292.5, "ЗСЗ"),
        (315.0, "СЗ"),
        (337.5, "ССЗ"),
        (360.0, "С"),
    ];
    names
        .iter()
        .min_by(|a, b| (a.0 - d).abs().partial_cmp(&(b.0 - d).abs()).unwrap())
        .map(|x| x.1.to_string())
        .unwrap_or_else(|| "—".to_string())
}

pub fn parse_wind_dir(text: &str) -> Option<f64> {
    let cleaned = text
        .trim()
        .to_lowercase()
        .replace("дующий с", "");
    let cleaned = cleaned.trim().trim_matches(|c| c == '.' || c == ',');
    if cleaned.is_empty() {
        return None;
    }

    for &(key, val) in WIND_DIR_PAIRS {
        if cleaned == key {
            return Some(val);
        }
    }
    for &(key, val) in WIND_DIR_PAIRS {
        if cleaned.contains(key) {
            return Some(val);
        }
    }
    None
}

fn clean_el_text(el: ElementRef<'_>) -> String {
    el.text()
        .flat_map(|s| s.split_whitespace())
        .collect::<Vec<_>>()
        .join(" ")
}

fn clean_doc_text(doc: &Html) -> String {
    doc.root_element()
        .text()
        .flat_map(|s| s.split_whitespace())
        .collect::<Vec<_>>()
        .join(" ")
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    let count = s.chars().count();
    if count > max_chars {
        let truncated: String = s.chars().take(max_chars).collect();
        format!("{truncated}...")
    } else {
        s.to_string()
    }
}

fn round_decimals(v: f64, decimals: i32) -> f64 {
    let factor = 10f64.powi(decimals);
    let r = (v * factor).round() / factor;
    if r == 0.0 { 0.0 } else { r }
}

fn parse_signed_f64(raw: &str) -> Option<f64> {
    let normalized = raw.replace(['\u{2212}', '\u{2013}'], "-").replace(',', ".");
    let cleaned: String = normalized
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '+' || *c == '-' || *c == '.')
        .collect();
    cleaned.parse::<f64>().ok()
}

static RE_RP5_TEMP: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"([+\-]?\d+(?:\.\d+)?)\s*°C").unwrap());
static RE_NUMBER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"([+\-]?\d+(?:\.\d+)?)").unwrap());
static RE_RP5_HUM_ARCH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"влажность\s*\(([0-9]+)%\)").unwrap());
static RE_RP5_HUM_TBL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"Влажность\s*,\s*%\s*([0-9]+)").unwrap());
static RE_RP5_WIND: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"ветер\s*\(([0-9]+(?:\.[0-9]+)?)\s*м/с\)").unwrap());
static RE_RP5_WDIR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"дующий с\s+([а-яёА-ЯЁ\-]+)").unwrap());
static RE_RP5_PRESS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"Давление\s*,\s*мм рт\. ст\..*?(\d{3})").unwrap());
static RE_RP5_RAIN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"Осадки,\s*мм(?:\s*Осадки,\s*дюймы)?\s+([0-9]+(?:\.[0-9]+)?)").unwrap());

static RE_YA_WIND: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\d+[\.,]?\d*)\s*м/с(?:,\s*([А-Яа-яЁёA-Za-z]+))?").unwrap());
static RE_YA_HUM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\d+)\s*%").unwrap());
static RE_YA_PRESS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\d+)\s*мм рт\. ст\.").unwrap());

static SEL_RP5_ARCH: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse("div.ArchiveInfo").unwrap());
static SEL_RP5_ARCH_TEMP: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse("[class*='ArchiveTemp']").unwrap());

static SEL_GIS_TEMP: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse("temperature-value").unwrap());
static SEL_GIS_WIND: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse("speed-value").unwrap());
static SEL_GIS_PRESS: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse("pressure-value").unwrap());
static SEL_GIS_ITEM: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".now-info-item").unwrap());
static SEL_GIS_TITLE: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".item-title").unwrap());
static SEL_GIS_VALUE: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".item-value").unwrap());
static SEL_GIS_MEASURE: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".item-measure").unwrap());
static SEL_GIS_DESC: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".now-desc").unwrap());

static SEL_YA_TEMP: LazyLock<Selector> = LazyLock::new(|| {
    Selector::parse("[class*='FactWithoutCharacter_temperature'], [class*='AppFactTemperature_value'], [class*='temp__value']").unwrap()
});
static SEL_YA_PROPS: LazyLock<Selector> = LazyLock::new(|| {
    Selector::parse("[class*='AppWarningsItemWeather_container'], [class*='Fact_properties'], [class*='fact__props']").unwrap()
});
static SEL_YA_DETAILS: LazyLock<Selector> = LazyLock::new(|| {
    Selector::parse("[class*='AppDetails_details__text'], [class*='details__text']").unwrap()
});

pub async fn parse_rp5(client: &Client, url: &str) -> SourceWeather {
    let mut data = SourceWeather::new("RP5", "Расписание Погоды (RP5)", url, "Данные с метеостанции");
    let body = match fetch_html(client, url).await {
        Ok(b) => b,
        Err(e) => {
            data.status = "error".to_string();
            data.error = Some(e);
            return data;
        }
    };

    let doc = Html::parse_document(&body);
    let arch_text = doc
        .select(&SEL_RP5_ARCH)
        .next()
        .map(clean_el_text)
        .unwrap_or_default();

    if let Some(cap) = RE_RP5_TEMP.captures(&arch_text) {
        data.temperature = cap[1].parse::<f64>().ok();
    } else if let Some(el) = doc.select(&SEL_RP5_ARCH_TEMP).next() {
        let txt = clean_el_text(el);
        if let Some(cap) = RE_NUMBER.captures(&txt) {
            data.temperature = cap[1].parse::<f64>().ok();
        }
    }

    let full_txt = clean_doc_text(&doc);

    if let Some(cap) = RE_RP5_HUM_ARCH.captures(&arch_text) {
        data.humidity = cap[1].parse::<f64>().ok();
    } else if let Some(cap) = RE_RP5_HUM_TBL.captures(&full_txt) {
        data.humidity = cap[1].parse::<f64>().ok();
    }

    if let Some(cap) = RE_RP5_WIND.captures(&arch_text) {
        data.wind_speed = cap[1].parse::<f64>().ok();
    }
    if let Some(cap) = RE_RP5_WDIR.captures(&arch_text) {
        let deg = parse_wind_dir(&cap[1]);
        data.wind_direction = deg;
        data.wind_dir_name = deg_to_dir_name(deg);
    }

    if let Some(cap) = RE_RP5_PRESS.captures(&full_txt) {
        if let Ok(pmm) = cap[1].parse::<f64>() {
            data.pressure_mm = Some(pmm);
            data.pressure_hpa = Some(round_decimals(pmm * 1.33322, 1));
        }
    }

    if let Some(cap) = RE_RP5_RAIN.captures(&full_txt) {
        data.rain = cap[1].parse::<f64>().ok();
    } else {
        let low = arch_text.to_lowercase();
        if low.contains("дождь") || low.contains("ливень") || low.contains("снег") {
            data.rain = Some(0.28);
        } else {
            data.rain = Some(0.0);
        }
    }

    if !arch_text.is_empty() {
        data.condition = truncate_chars(&arch_text, 120);
    }

    data
}

pub async fn parse_gismeteo(client: &Client, url: &str) -> SourceWeather {
    let mut data = SourceWeather::new("Gismeteo", "Гисметео (Gismeteo)", url, "Текущая погода");
    let body = match fetch_html(client, url).await {
        Ok(b) => b,
        Err(e) => {
            data.status = "error".to_string();
            data.error = Some(e);
            return data;
        }
    };

    let doc = Html::parse_document(&body);

    if let Some(el) = doc.select(&SEL_GIS_TEMP).next() {
        if let Some(v) = el.value().attr("value") {
            data.temperature = parse_signed_f64(v);
        }
    }

    if let Some(el) = doc.select(&SEL_GIS_WIND).next() {
        if let Some(v) = el.value().attr("value") {
            data.wind_speed = v.parse::<f64>().ok();
        }
    }

    if let Some(el) = doc.select(&SEL_GIS_PRESS).next() {
        if let Some(v) = el.value().attr("value") {
            if let Ok(pmm) = v.parse::<f64>() {
                data.pressure_mm = Some(pmm);
                data.pressure_hpa = Some(round_decimals(pmm * 1.33322, 1));
            }
        }
    }

    for item in doc.select(&SEL_GIS_ITEM) {
        let title_text = item
            .select(&SEL_GIS_TITLE)
            .next()
            .map(clean_el_text)
            .unwrap_or_default();

        if title_text.contains("Влажность") {
            if let Some(val_el) = item.select(&SEL_GIS_VALUE).next() {
                let digits: String = clean_el_text(val_el)
                    .chars()
                    .filter(|c| c.is_ascii_digit())
                    .collect();
                if !digits.is_empty() {
                    data.humidity = digits.parse::<f64>().ok();
                }
            }
        } else if title_text.contains("Ветер") {
            if let Some(meas_el) = item.select(&SEL_GIS_MEASURE).next() {
                let meas_txt = clean_el_text(meas_el);
                if let Some(last_word) = meas_txt.split_whitespace().last() {
                    let deg = parse_wind_dir(last_word);
                    data.wind_direction = deg;
                    data.wind_dir_name = deg_to_dir_name(deg);
                }
            }
        }
    }

    if let Some(desc_el) = doc.select(&SEL_GIS_DESC).next() {
        let desc_text = clean_el_text(desc_el);
        if !desc_text.is_empty() {
            data.condition = desc_text.clone();
            let low = desc_text.to_lowercase();
            if low.contains("дождь") || low.contains("ливень") {
                data.rain = Some(0.5);
            } else if low.contains("снег") {
                data.rain = Some(0.2);
            } else {
                data.rain = Some(0.0);
            }
        }
    }

    data
}

pub async fn parse_yandex(client: &Client, url: &str) -> SourceWeather {
    let mut data = SourceWeather::new("Yandex", "Яндекс Погода", url, "Погода сейчас");
    let body = match fetch_html(client, url).await {
        Ok(b) => b,
        Err(e) => {
            data.status = "error".to_string();
            data.error = Some(e);
            return data;
        }
    };

    let doc = Html::parse_document(&body);

    if let Some(temp_el) = doc.select(&SEL_YA_TEMP).next() {
        let raw = clean_el_text(temp_el);
        data.temperature = parse_signed_f64(&raw);
    }

    if let Some(container) = doc.select(&SEL_YA_PROPS).next() {
        let text = clean_el_text(container);
        if let Some(cap) = RE_YA_WIND.captures(&text) {
            data.wind_speed = cap[1].replace(',', ".").parse::<f64>().ok();
            if let Some(dir_match) = cap.get(2) {
                let deg = parse_wind_dir(dir_match.as_str());
                data.wind_direction = deg;
                data.wind_dir_name = deg_to_dir_name(deg);
            }
        }
        if let Some(cap) = RE_YA_HUM.captures(&text) {
            data.humidity = cap[1].parse::<f64>().ok();
        }
        if let Some(cap) = RE_YA_PRESS.captures(&text) {
            if let Ok(pmm) = cap[1].parse::<f64>() {
                data.pressure_mm = Some(pmm);
                data.pressure_hpa = Some(round_decimals(pmm * 1.33322, 1));
            }
        }
    }

    if let Some(details) = doc.select(&SEL_YA_DETAILS).next() {
        let dt_text = clean_el_text(details);
        if !dt_text.is_empty() {
            data.condition = truncate_chars(&dt_text, 120);
            let low = dt_text.to_lowercase();
            if low.contains("дождь") || low.contains("ливень") {
                data.rain = Some(0.5);
            } else if low.contains("снег") {
                data.rain = Some(0.2);
            } else {
                data.rain = Some(0.0);
            }
        }
    }

    data
}

async fn fetch_html(client: &Client, url: &str) -> Result<String, String> {
    let resp = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("Сетевая ошибка: {e}"))?;

    let status = resp.status();
    if !status.is_success() {
        return Err(format!("HTTP {}", status.as_u16()));
    }

    resp.text()
        .await
        .map_err(|e| format!("Ошибка чтения ответа: {e}"))
}

pub fn circular_mean_degrees(angles: &[f64]) -> f64 {
    if angles.is_empty() {
        return 0.0;
    }
    let mut sin_sum = 0.0;
    let mut cos_sum = 0.0;
    for &a in angles {
        let rad = a.to_radians();
        sin_sum += rad.sin();
        cos_sum += rad.cos();
    }
    if sin_sum.abs() < 1e-6 && cos_sum.abs() < 1e-6 {
        return 0.0;
    }
    let mean_deg = sin_sum.atan2(cos_sum).to_degrees().rem_euclid(360.0);
    round_decimals(mean_deg, 1)
}

pub fn estimate_solar_lux_and_uv(lat: f64, lon: f64, cloudiness_pct: f64) -> (i64, f64) {
    let now = Utc::now();
    let day_of_year = now.ordinal() as f64;
    let hour_utc =
        now.hour() as f64 + now.minute() as f64 / 60.0 + now.second() as f64 / 3600.0;

    let angle_day = ((360.0 / 365.0) * (day_of_year - 81.0)).to_radians();
    let dec = 23.45 * angle_day.sin();
    let eot = 9.87 * (2.0 * angle_day).sin() - 7.53 * angle_day.cos() - 1.5 * angle_day.sin();

    let time_offset = (lon * 4.0 + eot) / 60.0;
    let solar_time = (hour_utc + time_offset).rem_euclid(24.0);
    let hra = 15.0 * (solar_time - 12.0);

    let lat_rad = lat.to_radians();
    let dec_rad = dec.to_radians();
    let hra_rad = hra.to_radians();

    let sin_alt = (lat_rad.sin() * dec_rad.sin()
        + lat_rad.cos() * dec_rad.cos() * hra_rad.cos())
    .clamp(-1.0, 1.0);
    let alt_deg = sin_alt.asin().to_degrees();

    if alt_deg <= -6.0 {
        (0, 0.0)
    } else if alt_deg <= 0.0 {
        let lux = (10.0 + (alt_deg + 6.0) / 6.0 * 250.0) as i64;
        (lux, 0.0)
    } else {
        let alt_sin = alt_deg.to_radians().sin().max(0.0);
        let clear_lux = 110_000.0 * alt_sin;
        let cloud_factor = (1.0 - (cloudiness_pct / 100.0) * 0.8).max(0.15);
        let lux = (clear_lux * cloud_factor).max(0.0) as i64;

        let max_uv = 10.0 * alt_sin;
        let uv = round_decimals((max_uv * cloud_factor).max(0.0), 1);
        (lux, uv)
    }
}

pub fn aggregate_weather(
    sources: &[&SourceWeather],
    lat: f64,
    lon: f64,
) -> Option<(MeteoPayload, AggregateDetails)> {
    let valid: Vec<&SourceWeather> = sources
        .iter()
        .copied()
        .filter(|s| s.status == "ok")
        .collect();

    if valid.is_empty() {
        return None;
    }

    let avg_field = |extractor: fn(&SourceWeather) -> Option<f64>| -> Option<f64> {
        let vals: Vec<f64> = valid.iter().filter_map(|s| extractor(s)).collect();
        if vals.is_empty() {
            None
        } else {
            Some(vals.iter().sum::<f64>() / vals.len() as f64)
        }
    };

    let avg_temp = avg_field(|s| s.temperature);
    let avg_hum = avg_field(|s| s.humidity);
    let avg_press_hpa = avg_field(|s| s.pressure_hpa);
    let avg_press_mm = avg_field(|s| s.pressure_mm);
    let avg_wind_spd = avg_field(|s| s.wind_speed);
    let avg_rain = avg_field(|s| s.rain);

    let wind_dirs: Vec<f64> = valid.iter().filter_map(|s| s.wind_direction).collect();
    let avg_wind_dir = circular_mean_degrees(&wind_dirs);

    let (estimated_lux, estimated_uv) =
        estimate_solar_lux_and_uv(lat, lon, avg_hum.unwrap_or(70.0));

    let pressure_hpa = avg_press_hpa.unwrap_or(1013.0).round() as i64;
    let payload = MeteoPayload {
        temperature: round_decimals(avg_temp.unwrap_or(0.0), 1),
        humidity: avg_hum.unwrap_or(50.0).round() as i64,
        pressure: pressure_hpa,
        wind_speed: round_decimals(avg_wind_spd.unwrap_or(0.0), 1),
        wind_direction: round_decimals(avg_wind_dir, 1),
        rain: round_decimals(avg_rain.unwrap_or(0.0), 2),
        light: estimated_lux,
        uv: round_decimals(estimated_uv, 1),
    };

    let details = AggregateDetails {
        sources_count: valid.len(),
        sources_names: valid.iter().map(|s| s.source.clone()).collect(),
        pressure_mm: round_decimals(
            avg_press_mm.unwrap_or_else(|| pressure_hpa as f64 / 1.33322),
            1,
        ),
        wind_dir_name: deg_to_dir_name(Some(payload.wind_direction)),
        calculated_at: chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
    };

    Some((payload, details))
}
