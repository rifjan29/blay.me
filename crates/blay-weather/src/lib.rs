//! Opt-in Smart Weather Companion backed by Open-Meteo (zero API key,
//! trusted WMO/NOAA/BMKG-aligned forecast data, strict host allowlist).
//!
//! All network calls stay strictly inside Rust (frontend stays zero-network per
//! ADR-0009) and callers cache responses locally in SQLite.

#![forbid(unsafe_code)]

use std::time::Duration;

use blay_core::model::companion::WeatherConfig;
use serde::{Deserialize, Serialize};

const HTTP_TIMEOUT: Duration = Duration::from_secs(8);
const USER_AGENT: &str = "blay.me/0.2 (local-first desktop companion)";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HourlyForecast {
    pub time: String,
    pub temp_c: f64,
    pub precip_prob_pct: u8,
    pub weather_code: u16,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyForecast {
    pub date: String,
    pub temp_max_c: f64,
    pub temp_min_c: f64,
    pub precip_prob_max_pct: u8,
    pub weather_code: u16,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeatherSnapshot {
    pub location_name: String,
    pub latitude: f64,
    pub longitude: f64,
    pub current_temp_c: f64,
    pub feels_like_c: f64,
    pub humidity_pct: u8,
    pub wind_kmh: f64,
    pub weather_code: u16,
    pub condition_key: String,
    pub is_day: bool,
    pub is_raining_now: bool,
    pub rain_approaching: bool,
    pub next_rain_prob_pct: u8,
    pub extreme_alert: Option<String>,
    pub hourly: Vec<HourlyForecast>,
    pub daily: Vec<DailyForecast>,
    pub fetched_at: i64,
    pub from_cache: bool,
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocationCandidate {
    pub name: String,
    pub country: String,
    pub admin1: Option<String>,
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Debug, thiserror::Error)]
pub enum WeatherError {
    #[error("weather request failed: {0}")]
    Network(String),
    #[error("weather response invalid: {0}")]
    Parse(String),
    #[error("automatic location requires explicit user consent")]
    ConsentRequired,
}

fn build_agent() -> ureq::Agent {
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(HTTP_TIMEOUT))
        .user_agent(USER_AGENT)
        .build();
    config.into()
}

pub fn classify_wmo(code: u16) -> (&'static str, bool) {
    match code {
        0 => ("clear", false),
        1 | 2 => ("partly_cloudy", false),
        3 => ("overcast", false),
        45 | 48 => ("fog", false),
        51 | 53 | 55 | 56 | 57 => ("drizzle", true),
        61 | 63 | 65 | 66 | 67 | 80 | 81 | 82 => ("rain", true),
        71 | 73 | 75 | 77 | 85 | 86 => ("snow", false),
        95 | 96 | 99 => ("thunderstorm", true),
        _ => ("cloudy", false),
    }
}

pub fn detect_extreme_alert(code: u16, temp_c: f64, wind_kmh: f64) -> Option<String> {
    if matches!(code, 95 | 96 | 99) {
        return Some("thunderstorm".to_owned());
    }
    if matches!(code, 65 | 82) {
        return Some("heavy_rain".to_owned());
    }
    if wind_kmh >= 50.0 {
        return Some("high_wind".to_owned());
    }
    if temp_c >= 37.0 {
        return Some("extreme_heat".to_owned());
    }
    if temp_c <= 0.0 {
        return Some("freezing".to_owned());
    }
    None
}

#[derive(Deserialize)]
struct OpenMeteoResponse {
    current: OpenMeteoCurrent,
    hourly: OpenMeteoHourly,
    daily: OpenMeteoDaily,
}

#[derive(Deserialize)]
struct OpenMeteoCurrent {
    temperature_2m: f64,
    apparent_temperature: f64,
    relative_humidity_2m: f64,
    wind_speed_10m: f64,
    weather_code: u16,
    is_day: u8,
}

#[derive(Deserialize)]
struct OpenMeteoHourly {
    time: Vec<String>,
    temperature_2m: Vec<f64>,
    precipitation_probability: Vec<Option<f64>>,
    weather_code: Vec<u16>,
}

#[derive(Deserialize)]
struct OpenMeteoDaily {
    time: Vec<String>,
    temperature_2m_max: Vec<f64>,
    temperature_2m_min: Vec<f64>,
    precipitation_probability_max: Vec<Option<f64>>,
    weather_code: Vec<u16>,
}

/// Fetches fresh weather from `api.open-meteo.com` for the configured coordinates.
pub fn fetch_weather(
    config: &WeatherConfig,
    now_unix: i64,
) -> Result<WeatherSnapshot, WeatherError> {
    let cfg = config.clone().sanitized();
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={:.4}&longitude={:.4}&current=temperature_2m,apparent_temperature,relative_humidity_2m,weather_code,wind_speed_10m,is_day&hourly=temperature_2m,precipitation_probability,weather_code&daily=weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max&timezone=auto&forecast_days=5&forecast_hours=12",
        cfg.latitude, cfg.longitude
    );
    let agent = build_agent();
    let parsed: OpenMeteoResponse = agent
        .get(&url)
        .call()
        .map_err(|e| WeatherError::Network(e.to_string()))?
        .body_mut()
        .read_json()
        .map_err(|e| WeatherError::Parse(e.to_string()))?;

    let (condition_key, is_raining_now) = classify_wmo(parsed.current.weather_code);
    let hourly: Vec<HourlyForecast> = parsed
        .hourly
        .time
        .iter()
        .enumerate()
        .take(12)
        .filter_map(|(i, time)| {
            let temp_c = *parsed.hourly.temperature_2m.get(i)?;
            let prob = parsed
                .hourly
                .precipitation_probability
                .get(i)
                .and_then(|v| *v)
                .unwrap_or(0.0)
                .clamp(0.0, 100.0)
                .round() as u8;
            let code = *parsed.hourly.weather_code.get(i).unwrap_or(&0);
            Some(HourlyForecast {
                time: time.clone(),
                temp_c,
                precip_prob_pct: prob,
                weather_code: code,
            })
        })
        .collect();

    let daily: Vec<DailyForecast> = parsed
        .daily
        .time
        .iter()
        .enumerate()
        .take(5)
        .filter_map(|(i, date)| {
            let max_c = *parsed.daily.temperature_2m_max.get(i)?;
            let min_c = *parsed.daily.temperature_2m_min.get(i)?;
            let prob = parsed
                .daily
                .precipitation_probability_max
                .get(i)
                .and_then(|v| *v)
                .unwrap_or(0.0)
                .clamp(0.0, 100.0)
                .round() as u8;
            let code = *parsed.daily.weather_code.get(i).unwrap_or(&0);
            Some(DailyForecast {
                date: date.clone(),
                temp_max_c: max_c,
                temp_min_c: min_c,
                precip_prob_max_pct: prob,
                weather_code: code,
            })
        })
        .collect();

    let next_rain_prob_pct = hourly
        .iter()
        .take(4)
        .map(|h| h.precip_prob_pct)
        .max()
        .unwrap_or(0);
    let rain_approaching = !is_raining_now
        && (next_rain_prob_pct >= 55
            || hourly
                .iter()
                .take(4)
                .any(|h| classify_wmo(h.weather_code).1));
    let extreme_alert = detect_extreme_alert(
        parsed.current.weather_code,
        parsed.current.temperature_2m,
        parsed.current.wind_speed_10m,
    );

    Ok(WeatherSnapshot {
        location_name: cfg.location_name,
        latitude: cfg.latitude,
        longitude: cfg.longitude,
        current_temp_c: parsed.current.temperature_2m,
        feels_like_c: parsed.current.apparent_temperature,
        humidity_pct: parsed
            .current
            .relative_humidity_2m
            .clamp(0.0, 100.0)
            .round() as u8,
        wind_kmh: parsed.current.wind_speed_10m.max(0.0),
        weather_code: parsed.current.weather_code,
        condition_key: condition_key.to_owned(),
        is_day: parsed.current.is_day != 0,
        is_raining_now,
        rain_approaching,
        next_rain_prob_pct,
        extreme_alert,
        hourly,
        daily,
        fetched_at: now_unix,
        from_cache: false,
        source: "Open-Meteo".to_owned(),
    })
}

#[derive(Deserialize)]
struct GeoResponse {
    results: Option<Vec<GeoItem>>,
}

#[derive(Deserialize)]
struct GeoItem {
    name: String,
    country: Option<String>,
    admin1: Option<String>,
    latitude: f64,
    longitude: f64,
}

fn percent_encode_query(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for b in input.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else if b == b' ' {
            out.push_str("%20");
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Searches matching cities via Open-Meteo's public geocoding API.
pub fn search_locations(query: &str) -> Result<Vec<LocationCandidate>, WeatherError> {
    let trimmed = query.trim();
    if trimmed.len() < 2 {
        return Ok(Vec::new());
    }
    let encoded = percent_encode_query(&trimmed.chars().take(64).collect::<String>());
    let url = format!(
        "https://geocoding-api.open-meteo.com/v1/search?name={encoded}&count=6&language=id&format=json"
    );
    let agent = build_agent();
    let parsed: GeoResponse = agent
        .get(&url)
        .call()
        .map_err(|e| WeatherError::Network(e.to_string()))?
        .body_mut()
        .read_json()
        .map_err(|e| WeatherError::Parse(e.to_string()))?;

    Ok(parsed
        .results
        .unwrap_or_default()
        .into_iter()
        .map(|item| LocationCandidate {
            name: item.name,
            country: item.country.unwrap_or_default(),
            admin1: item.admin1,
            latitude: item.latitude,
            longitude: item.longitude,
        })
        .collect())
}

#[derive(Deserialize)]
struct IpGeoResponse {
    success: Option<bool>,
    city: Option<String>,
    country: Option<String>,
    latitude: Option<f64>,
    longitude: Option<f64>,
}

/// Coarse IP-based location lookup. Strictly blocked unless user explicitly
/// granted auto-location consent.
pub fn detect_location_with_consent(consent: bool) -> Result<LocationCandidate, WeatherError> {
    if !consent {
        return Err(WeatherError::ConsentRequired);
    }
    let agent = build_agent();
    let parsed: IpGeoResponse = agent
        .get("https://ipwho.is/")
        .call()
        .map_err(|e| WeatherError::Network(e.to_string()))?
        .body_mut()
        .read_json()
        .map_err(|e| WeatherError::Parse(e.to_string()))?;
    if parsed.success == Some(false) {
        return Err(WeatherError::Network(
            "IP geolocation unavailable".to_owned(),
        ));
    }
    let (Some(lat), Some(lon)) = (parsed.latitude, parsed.longitude) else {
        return Err(WeatherError::Parse("missing coordinates".to_owned()));
    };
    let city = parsed.city.unwrap_or_else(|| "Current Location".to_owned());
    let country = parsed.country.unwrap_or_default();
    Ok(LocationCandidate {
        name: if country.is_empty() {
            city
        } else {
            format!("{city}, {country}")
        },
        country,
        admin1: None,
        latitude: lat,
        longitude: lon,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_wmo_rain_and_extreme_alerts() {
        assert_eq!(classify_wmo(0), ("clear", false));
        assert_eq!(classify_wmo(61), ("rain", true));
        assert_eq!(classify_wmo(95), ("thunderstorm", true));
        assert_eq!(
            detect_extreme_alert(95, 29.0, 20.0).as_deref(),
            Some("thunderstorm")
        );
        assert_eq!(
            detect_extreme_alert(0, 38.5, 10.0).as_deref(),
            Some("extreme_heat")
        );
        assert_eq!(detect_extreme_alert(0, 28.0, 12.0), None);
    }

    #[test]
    fn auto_location_refuses_without_explicit_consent() {
        let err = detect_location_with_consent(false).unwrap_err();
        assert!(matches!(err, WeatherError::ConsentRequired));
    }
}
