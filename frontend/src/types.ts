export interface AppConfig {
  station_token: string;
  station_name: string;
  cloud_host: string;
  publish_interval_sec: number;
  auto_publish: boolean;
  city_name: string;
  city_lat: number;
  city_lon: number;
  rp5_url: string;
  gismeteo_url: string;
  yandex_url: string;
  host: string;
  port: number;
}

export interface SourceWeather {
  source: string;
  name: string;
  url: string;
  temperature: number | null;
  humidity: number | null;
  pressure_mm: number | null;
  pressure_hpa: number | null;
  wind_speed: number | null;
  wind_direction: number | null;
  wind_dir_name: string;
  rain: number | null;
  condition: string;
  updated_at: string;
  status: string;
  error: string | null;
}

export interface SourcesMap {
  rp5: SourceWeather | null;
  gismeteo: SourceWeather | null;
  yandex: SourceWeather | null;
}

export interface MeteoPayload {
  temperature: number;
  humidity: number;
  pressure: number;
  wind_speed: number;
  wind_direction: number;
  rain: number;
  light: number;
  uv: number;
}

export interface AggregateDetails {
  sources_count: number;
  sources_names: string[];
  pressure_mm: number;
  wind_dir_name: string;
  calculated_at: string;
}

export interface SenderStatus {
  last_publish_datetime: string;
  last_publish_code: number | null;
  last_publish_status: string;
  last_error: string | null;
  ok_count: number;
  err_count: number;
  remaining_cooldown_sec: number;
}

export interface StatusResponse {
  config: AppConfig;
  sources: SourcesMap;
  aggregated: MeteoPayload | null;
  details: AggregateDetails | null;
  last_scrape_time: number;
  last_scrape_datetime: string;
  last_scrape_duration_ms: number | null;
  is_scraping: boolean;
  is_sending: boolean;
  sender: SenderStatus;
  countdown_sec: number;
}

export interface SendHistoryItem {
  timestamp: string;
  url: string;
  code: number | null;
  ok: boolean;
  response: unknown;
  payload: MeteoPayload;
  error: string | null;
}

export interface SendActionResult {
  ok: boolean;
  code?: number | null;
  message?: string | null;
  error?: string | null;
  retry_after_sec?: number | null;
}
