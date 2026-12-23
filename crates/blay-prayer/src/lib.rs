//! Offline astronomical Prayer & Ramadan Companion (100% local, zero network).
//!
//! Computes Fajr, Sunrise, Dhuhr, Asr (Shafi'i / Hanafi), Maghrib, Isha, and
//! Imsak from geographic coordinates, UTC offset, calculation method, and
//! manual minute adjustments, plus Hijri calendar date, Ramadan Sahur/Iftar
//! detection, and optional Monday/Thursday Sunnah fasting awareness.

#![forbid(unsafe_code)]

use blay_core::model::companion::{AsrMadhab, PrayerConfig, PrayerMethod};
use chrono::{Datelike, FixedOffset, Local, TimeZone, Timelike, Weekday};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrayerTimeEntry {
    pub id: String,
    pub hhmm: String,
    pub minutes_from_midnight: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HijriDate {
    pub day: u8,
    pub month: u8,
    pub month_name: String,
    pub year: i32,
    pub is_ramadan: bool,
    pub formatted: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NextPrayerCountdown {
    pub id: String,
    pub hhmm: String,
    pub remaining_seconds: u64,
    pub is_tomorrow: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrayerDaySchedule {
    pub enabled: bool,
    pub date_gregorian: String,
    pub location_name: String,
    pub timezone_offset_min: i32,
    pub hijri: HijriDate,
    pub imsak: PrayerTimeEntry,
    pub prayers: Vec<PrayerTimeEntry>,
    pub next_prayer: NextPrayerCountdown,
    pub is_monday_or_thursday: bool,
    pub sunnah_fasting_note: bool,
    pub upcoming_alert: Option<UpcomingPrayerAlert>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpcomingPrayerAlert {
    pub kind: String,
    pub prayer_id: String,
    pub minutes_left: u16,
    pub hhmm: String,
}

#[derive(Debug, Clone, Copy)]
struct MethodParams {
    fajr_angle: f64,
    isha_angle: Option<f64>,
    isha_minutes_after_maghrib: Option<f64>,
}

fn method_params(method: PrayerMethod, is_ramadan: bool) -> MethodParams {
    match method {
        PrayerMethod::Kemenag | PrayerMethod::Singapore => MethodParams {
            fajr_angle: 20.0,
            isha_angle: Some(18.0),
            isha_minutes_after_maghrib: None,
        },
        PrayerMethod::Mwl => MethodParams {
            fajr_angle: 18.0,
            isha_angle: Some(17.0),
            isha_minutes_after_maghrib: None,
        },
        PrayerMethod::Isna => MethodParams {
            fajr_angle: 15.0,
            isha_angle: Some(15.0),
            isha_minutes_after_maghrib: None,
        },
        PrayerMethod::UmmAlQura => MethodParams {
            fajr_angle: 18.5,
            isha_angle: None,
            isha_minutes_after_maghrib: Some(if is_ramadan { 120.0 } else { 90.0 }),
        },
        PrayerMethod::Egyptian => MethodParams {
            fajr_angle: 19.5,
            isha_angle: Some(17.5),
            isha_minutes_after_maghrib: None,
        },
        PrayerMethod::Karachi => MethodParams {
            fajr_angle: 18.0,
            isha_angle: Some(18.0),
            isha_minutes_after_maghrib: None,
        },
    }
}

/// Computes the prayer schedule for `now_unix` using the provided configuration.
pub fn compute_schedule(config: &PrayerConfig, now_unix: i64) -> PrayerDaySchedule {
    let cfg = config.clone().sanitized();
    let tz_offset_secs = cfg
        .timezone_offset_min
        .map(|m| m * 60)
        .unwrap_or_else(|| Local::now().offset().local_minus_utc());
    let tz = FixedOffset::east_opt(tz_offset_secs)
        .unwrap_or_else(|| FixedOffset::east_opt(7 * 3600).expect("valid UTC+7 offset"));
    let local_dt = tz
        .timestamp_opt(now_unix, 0)
        .single()
        .unwrap_or_else(|| tz.timestamp_opt(0, 0).unwrap());

    let year = local_dt.year();
    let month = local_dt.month() as i32;
    let day = local_dt.day() as i32;
    let tz_hours = f64::from(tz_offset_secs) / 3600.0;

    let hijri = gregorian_to_hijri(year, month, day, cfg.hijri_day_adjustment);
    let params = method_params(cfg.method, hijri.is_ramadan);
    let jd = julian_date(year, month, day);

    let (fajr_h, _sunrise_h, dhuhr_h, asr_h, maghrib_h, isha_h) = compute_solar_hours(
        jd,
        cfg.latitude,
        cfg.longitude,
        tz_hours,
        params,
        cfg.madhab,
    );

    let fajr_min = hours_to_minutes(fajr_h) + i32::from(cfg.offsets.fajr);
    let dhuhr_min = hours_to_minutes(dhuhr_h) + i32::from(cfg.offsets.dhuhr);
    let asr_min = hours_to_minutes(asr_h) + i32::from(cfg.offsets.asr);
    let maghrib_min = hours_to_minutes(maghrib_h) + i32::from(cfg.offsets.maghrib);
    let isha_min = hours_to_minutes(isha_h) + i32::from(cfg.offsets.isha);
    let imsak_min = (fajr_min - i32::from(cfg.imsak_before_fajr_min)).max(0);

    let imsak = make_entry("imsak", imsak_min);
    let prayers = vec![
        make_entry("fajr", fajr_min),
        make_entry("dhuhr", dhuhr_min),
        make_entry("asr", asr_min),
        make_entry("maghrib", maghrib_min),
        make_entry("isha", isha_min),
    ];

    let now_secs_today = i64::from(local_dt.hour()) * 3600
        + i64::from(local_dt.minute()) * 60
        + i64::from(local_dt.second());

    let next_prayer = find_next_prayer(&prayers, now_secs_today);
    let weekday = local_dt.weekday();
    let is_monday_or_thursday = matches!(weekday, Weekday::Mon | Weekday::Thu);

    let upcoming_alert =
        detect_upcoming_alert(&cfg, &hijri, &imsak, &prayers, now_secs_today, &next_prayer);

    PrayerDaySchedule {
        enabled: cfg.enabled,
        date_gregorian: format!("{year:04}-{month:02}-{day:02}"),
        location_name: cfg.location_name,
        timezone_offset_min: tz_offset_secs / 60,
        hijri,
        imsak,
        prayers,
        next_prayer,
        is_monday_or_thursday,
        sunnah_fasting_note: cfg.monday_thursday_fasting && is_monday_or_thursday,
        upcoming_alert,
    }
}

fn detect_upcoming_alert(
    cfg: &PrayerConfig,
    hijri: &HijriDate,
    imsak: &PrayerTimeEntry,
    prayers: &[PrayerTimeEntry],
    now_secs_today: i64,
    next_prayer: &NextPrayerCountdown,
) -> Option<UpcomingPrayerAlert> {
    if !cfg.enabled {
        return None;
    }
    let window_secs = u64::from(cfg.reminder_before_min) * 60;

    // Ramadan Sahur alert: 1..=35 minutes before Imsak.
    if hijri.is_ramadan && cfg.sahur_reminder_enabled {
        let imsak_secs = i64::from(imsak.minutes_from_midnight) * 60;
        let diff = imsak_secs - now_secs_today;
        if diff > 0 && diff <= 35 * 60 {
            return Some(UpcomingPrayerAlert {
                kind: "sahur".to_owned(),
                prayer_id: "imsak".to_owned(),
                minutes_left: ((diff + 59) / 60) as u16,
                hhmm: imsak.hhmm.clone(),
            });
        }
    }

    // Ramadan Iftar alert: 1..=15 minutes before Maghrib.
    if hijri.is_ramadan && cfg.iftar_reminder_enabled {
        if let Some(maghrib) = prayers.iter().find(|p| p.id == "maghrib") {
            let maghrib_secs = i64::from(maghrib.minutes_from_midnight) * 60;
            let diff = maghrib_secs - now_secs_today;
            if diff > 0 && diff <= 15 * 60 {
                return Some(UpcomingPrayerAlert {
                    kind: "iftar".to_owned(),
                    prayer_id: "maghrib".to_owned(),
                    minutes_left: ((diff + 59) / 60) as u16,
                    hhmm: maghrib.hhmm.clone(),
                });
            }
        }
    }

    if window_secs > 0 && !next_prayer.is_tomorrow && next_prayer.remaining_seconds <= window_secs {
        let minutes_left = next_prayer.remaining_seconds.div_ceil(60) as u16;
        return Some(UpcomingPrayerAlert {
            kind: "prayer".to_owned(),
            prayer_id: next_prayer.id.clone(),
            minutes_left,
            hhmm: next_prayer.hhmm.clone(),
        });
    }

    None
}

fn find_next_prayer(prayers: &[PrayerTimeEntry], now_secs_today: i64) -> NextPrayerCountdown {
    for entry in prayers {
        let target_secs = i64::from(entry.minutes_from_midnight) * 60;
        if target_secs > now_secs_today {
            return NextPrayerCountdown {
                id: entry.id.clone(),
                hhmm: entry.hhmm.clone(),
                remaining_seconds: (target_secs - now_secs_today) as u64,
                is_tomorrow: false,
            };
        }
    }
    let fajr = &prayers[0];
    let tomorrow_secs = 24 * 3600 + i64::from(fajr.minutes_from_midnight) * 60;
    NextPrayerCountdown {
        id: fajr.id.clone(),
        hhmm: fajr.hhmm.clone(),
        remaining_seconds: (tomorrow_secs - now_secs_today).max(0) as u64,
        is_tomorrow: true,
    }
}

fn make_entry(id: &str, minutes: i32) -> PrayerTimeEntry {
    let normalized = minutes.rem_euclid(24 * 60);
    let h = normalized / 60;
    let m = normalized % 60;
    PrayerTimeEntry {
        id: id.to_owned(),
        hhmm: format!("{h:02}:{m:02}"),
        minutes_from_midnight: normalized,
    }
}

fn hours_to_minutes(hours: f64) -> i32 {
    if !hours.is_finite() {
        return 0;
    }
    (hours * 60.0).round() as i32
}

fn julian_date(year: i32, month: i32, day: i32) -> f64 {
    let (y, m) = if month <= 2 {
        (year - 1, month + 12)
    } else {
        (year, month)
    };
    let a = (f64::from(y) / 100.0).floor();
    let b = 2.0 - a + (a / 4.0).floor();
    (365.25 * f64::from(y + 4716)).floor()
        + (30.6001 * f64::from(m + 1)).floor()
        + f64::from(day)
        + b
        - 1524.5
}

fn fix_angle(deg: f64) -> f64 {
    deg.rem_euclid(360.0)
}

fn fix_hour(hours: f64) -> f64 {
    hours.rem_euclid(24.0)
}

/// Solar declination (radians) and equation of time (hours) for Julian Day.
fn sun_position(jd: f64) -> (f64, f64) {
    let d = jd - 2_451_545.0;
    let g = fix_angle(357.529 + 0.98560028 * d).to_radians();
    let q = fix_angle(280.459 + 0.98564736 * d);
    let l = fix_angle(q + 1.915 * g.sin() + 0.020 * (2.0 * g).sin()).to_radians();
    let e = (23.439 - 0.00000036 * d).to_radians();

    let ra = (e.cos() * l.sin()).atan2(l.cos()).to_degrees() / 15.0;
    let eqt = q / 15.0 - fix_hour(ra);
    let decl = (e.sin() * l.sin()).asin();
    (decl, eqt)
}

fn hour_angle_hours(lat_rad: f64, decl_rad: f64, altitude_deg: f64) -> Option<f64> {
    let num = altitude_deg.to_radians().sin() - lat_rad.sin() * decl_rad.sin();
    let den = lat_rad.cos() * decl_rad.cos();
    if den.abs() < 1e-10 {
        return None;
    }
    let cos_h = num / den;
    if !(-1.0..=1.0).contains(&cos_h) {
        return None;
    }
    Some(cos_h.acos().to_degrees() / 15.0)
}

fn compute_solar_hours(
    jd: f64,
    latitude: f64,
    longitude: f64,
    tz_hours: f64,
    params: MethodParams,
    madhab: AsrMadhab,
) -> (f64, f64, f64, f64, f64, f64) {
    // Evaluate near local solar noon for strong accuracy across longitudes.
    let jd_noon = jd + 0.5 - longitude / 360.0;
    let (decl, eqt) = sun_position(jd_noon);
    let lat_rad = latitude.to_radians();

    let dhuhr = 12.0 + tz_hours - longitude / 15.0 - eqt;
    let sun_half_day = hour_angle_hours(lat_rad, decl, -0.833).unwrap_or(6.0);
    let sunrise = dhuhr - sun_half_day;
    let maghrib = dhuhr + sun_half_day;

    let fajr_offset =
        hour_angle_hours(lat_rad, decl, -params.fajr_angle).unwrap_or(sun_half_day + 1.2);
    let fajr = dhuhr - fajr_offset;

    let shadow_factor = match madhab {
        AsrMadhab::Shafi => 1.0,
        AsrMadhab::Hanafi => 2.0,
    };
    let asr_alt = (1.0 / (shadow_factor + (lat_rad - decl).abs().tan()))
        .atan()
        .to_degrees();
    let asr_offset = hour_angle_hours(lat_rad, decl, asr_alt).unwrap_or(3.2);
    let asr = dhuhr + asr_offset;

    let isha = if let Some(mins) = params.isha_minutes_after_maghrib {
        maghrib + mins / 60.0
    } else if let Some(angle) = params.isha_angle {
        let off = hour_angle_hours(lat_rad, decl, -angle).unwrap_or(sun_half_day + 1.2);
        dhuhr + off
    } else {
        maghrib + 1.5
    };

    (fajr, sunrise, dhuhr, asr, maghrib, isha)
}

const HIJRI_MONTHS: [&str; 12] = [
    "Muharram",
    "Safar",
    "Rabiul Awal",
    "Rabiul Akhir",
    "Jumadil Awal",
    "Jumadil Akhir",
    "Rajab",
    "Syaban",
    "Ramadan",
    "Syawal",
    "Zulkaidah",
    "Zulhijah",
];

/// Tabular/Kuwaiti Gregorian → Hijri calendar conversion with user day offset.
pub fn gregorian_to_hijri(year: i32, month: i32, day: i32, adjustment_days: i8) -> HijriDate {
    let jd = julian_date(year, month, day).floor() as i64 + 1 + i64::from(adjustment_days);
    let l = jd - 1_948_440 + 10_632;
    let n = (l - 1) / 10_631;
    let l = l - 10_631 * n + 354;
    let j = ((10_985 - l) / 5_316) * ((50 * l) / 17_719) + (l / 5_670) * ((43 * l) / 15_238);
    let l = l - ((30 - j) / 15) * ((17_719 * j) / 50) - (j / 16) * ((15_238 * j) / 43) + 29;
    let h_month = ((24 * l) / 709).clamp(1, 12) as u8;
    let h_day = (l - (709 * i64::from(h_month)) / 24).clamp(1, 30) as u8;
    let h_year = (30 * n + j - 30) as i32;
    let month_name = HIJRI_MONTHS[(h_month - 1) as usize].to_owned();
    let formatted = format!("{h_day} {month_name} {h_year} H");

    HijriDate {
        day: h_day,
        month: h_month,
        month_name,
        year: h_year,
        is_ramadan: h_month == 9,
        formatted,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_realistic_jakarta_kemenag_prayer_times() {
        let cfg = PrayerConfig {
            enabled: true,
            location_name: "Jakarta".to_owned(),
            latitude: -6.2088,
            longitude: 106.8456,
            timezone_offset_min: Some(420), // UTC+7 WIB
            method: PrayerMethod::Kemenag,
            ..Default::default()
        };
        // 2026-06-21 10:00:00 WIB = 2026-06-21 03:00:00 UTC
        let ts = FixedOffset::east_opt(7 * 3600)
            .unwrap()
            .with_ymd_and_hms(2026, 6, 21, 10, 0, 0)
            .unwrap()
            .timestamp();
        let sched = compute_schedule(&cfg, ts);
        assert_eq!(sched.prayers.len(), 5);
        // Jakarta Fajr is always around 04:00–04:50, Dhuhr 11:30–12:15, Maghrib 17:35–18:20.
        assert!((240..=295).contains(&sched.prayers[0].minutes_from_midnight));
        assert!((690..=740).contains(&sched.prayers[1].minutes_from_midnight));
        assert!((1050..=1105).contains(&sched.prayers[3].minutes_from_midnight));
        assert_eq!(
            sched.imsak.minutes_from_midnight,
            sched.prayers[0].minutes_from_midnight - 10
        );
        assert_eq!(sched.next_prayer.id, "dhuhr");
        assert!(!sched.next_prayer.is_tomorrow);
    }

    #[test]
    fn converts_gregorian_to_hijri_and_detects_ramadan() {
        // March 2026 overlaps Ramadan 1447 H.
        let h = gregorian_to_hijri(2026, 3, 1, 0);
        assert_eq!(h.year, 1447);
        assert_eq!(h.month, 9);
        assert!(h.is_ramadan);
        assert!(h.formatted.contains("Ramadan"));
    }

    #[test]
    fn upcoming_alert_fires_inside_reminder_window() {
        let cfg = PrayerConfig {
            enabled: true,
            timezone_offset_min: Some(420),
            reminder_before_min: 15,
            ..Default::default()
        };
        let ts = FixedOffset::east_opt(7 * 3600)
            .unwrap()
            .with_ymd_and_hms(2026, 6, 21, 11, 50, 0)
            .unwrap()
            .timestamp();
        let sched = compute_schedule(&cfg, ts);
        let alert = sched.upcoming_alert.expect("expected dhuhr alert");
        assert_eq!(alert.prayer_id, "dhuhr");
        assert!(alert.minutes_left <= 15);
    }
}
