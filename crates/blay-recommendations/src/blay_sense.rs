//! Blay Sense — Local rule-based Smart Context Engine & Notification Intelligence.
//!
//! Pure deterministic engine (no IO, no clocks, no AI API calls). Combines
//! real telemetry, wellbeing/activity mode, weather, prayer/Ramadan, daily
//! reminders, and optional developer signals into prioritized contextual
//! suggestions, mascot mood selection, and deduplicated notification gating.

use std::collections::HashMap;

use blay_core::model::companion::{
    parse_hhmm_minutes, ActivityMode, MascotFrequency, NotificationIntelligenceConfig,
    NotificationPriority,
};
use blay_core::model::wellbeing::{NotificationKind, WellbeingState};
use serde::{Deserialize, Serialize};

/// Real-condition expressions supported by the Living Mascot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MascotMood {
    #[default]
    Happy,
    Sleepy,
    Focus,
    Relaxed,
    Concerned,
    Excited,
    Celebrating,
    Rainy,
    LowBattery,
    HighCpu,
    HighRam,
    BreakTime,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DueReminderSignal {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub sound_enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrayerAlertSignal {
    pub rule_id: String,
    pub prayer_name: String,
    pub minutes_until: u16,
    pub is_ramadan_event: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DevContainerAlertSignal {
    pub container_name: String,
    pub memory_mb: Option<u64>,
    pub uptime_hours: Option<u64>,
}

/// Complete local context snapshot fed into Blay Sense.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlaySenseInput {
    pub now_unix: i64,
    /// Current local minute of day (`0..1440`) for quiet-hours evaluation.
    pub local_minute_of_day: u16,
    pub activity_mode: ActivityMode,
    pub wellbeing_state: WellbeingState,
    pub pomodoro_active: bool,
    pub pomodoro_just_finished: bool,
    pub active_since_break_secs: u64,
    pub break_interval_secs: u64,
    // System signals (real sensor readings; None if unavailable)
    pub cpu_pct: Option<f64>,
    pub ram_pct: Option<f64>,
    pub temp_c: Option<f64>,
    pub storage_pct: Option<f64>,
    pub battery_pct: Option<f64>,
    pub battery_charging: Option<bool>,
    pub top_ram_process: Option<String>,
    pub top_ram_mb: Option<u64>,
    // Weather signals (when enabled & cached)
    pub weather_raining_now: bool,
    pub weather_rain_prob_pct: Option<u8>,
    pub weather_temp_c: Option<f64>,
    pub weather_extreme_code: Option<String>,
    // Prayer / Ramadan signals (when enabled)
    pub prayer_alert: Option<PrayerAlertSignal>,
    pub fasting_sunnah_today: bool,
    // Daily life reminders currently due
    pub due_reminders: Vec<DueReminderSignal>,
    // Developer signals (when enabled)
    pub dev_alerts: Vec<DevContainerAlertSignal>,
}

impl Default for BlaySenseInput {
    fn default() -> Self {
        Self {
            now_unix: 0,
            local_minute_of_day: 0,
            activity_mode: ActivityMode::Santai,
            wellbeing_state: WellbeingState::Active,
            pomodoro_active: false,
            pomodoro_just_finished: false,
            active_since_break_secs: 0,
            break_interval_secs: 0,
            cpu_pct: None,
            ram_pct: None,
            temp_c: None,
            storage_pct: None,
            battery_pct: None,
            battery_charging: None,
            top_ram_process: None,
            top_ram_mb: None,
            weather_raining_now: false,
            weather_rain_prob_pct: None,
            weather_temp_c: None,
            weather_extreme_code: None,
            prayer_alert: None,
            fasting_sunnah_today: false,
            due_reminders: Vec::new(),
            dev_alerts: Vec::new(),
        }
    }
}

/// One prioritized contextual suggestion emitted by Blay Sense.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlaySenseSuggestion {
    pub rule_id: String,
    pub dedup_key: String,
    pub kind: NotificationKind,
    pub priority: NotificationPriority,
    pub mood: MascotMood,
    pub title_id: String,
    pub body_id: String,
    pub title_en: String,
    pub body_en: String,
    /// Suggested tab to jump to when clicked (`overview|life|prayer|weather|focus|developer`).
    pub target_tab: String,
    pub allow_sound: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlaySenseEvaluation {
    pub mood: MascotMood,
    pub suggestions: Vec<BlaySenseSuggestion>,
}

/// Evaluates all local rules deterministically and picks the living mascot mood.
pub fn evaluate_blay_sense(input: &BlaySenseInput) -> BlaySenseEvaluation {
    let mut suggestions = Vec::new();

    // 1. Critical / Important hardware signals
    if let Some(temp) = input.temp_c.filter(|v| v.is_finite()) {
        if temp >= 90.0 {
            suggestions.push(BlaySenseSuggestion {
                rule_id: "sense_thermal_critical".to_owned(),
                dedup_key: "sense_thermal_critical".to_owned(),
                kind: NotificationKind::Thermal,
                priority: NotificationPriority::Critical,
                mood: MascotMood::Concerned,
                title_id: format!("Suhu laptop tembus {:.0}°C!", temp),
                body_id: "Mesin kepanasan banget. Cek ventilasi atau kurangi beban berat dulu."
                    .to_owned(),
                title_en: format!("Laptop temperature reached {:.0}°C!", temp),
                body_en: "Hardware is running very hot. Check airflow or pause heavy workloads."
                    .to_owned(),
                target_tab: "overview".to_owned(),
                allow_sound: true,
            });
        } else if temp >= 82.0 {
            suggestions.push(BlaySenseSuggestion {
                rule_id: "sense_thermal_warm".to_owned(),
                dedup_key: "sense_thermal_warm".to_owned(),
                kind: NotificationKind::Thermal,
                priority: NotificationPriority::Important,
                mood: MascotMood::Concerned,
                title_id: format!("Suhu mulai hangat ({:.0}°C)", temp),
                body_id: "Kipas kerja ekstra keras. Pastikan aliran udara bawah laptop lega."
                    .to_owned(),
                title_en: format!("Temperature is running warm ({:.0}°C)", temp),
                body_en: "Fans are working hard. Make sure vents aren't blocked.".to_owned(),
                target_tab: "overview".to_owned(),
                allow_sound: false,
            });
        }
    }

    if let Some(ram) = input.ram_pct.filter(|v| v.is_finite()) {
        if ram >= 88.0 {
            let proc_hint_id = match (&input.top_ram_process, input.top_ram_mb) {
                (Some(name), Some(mb)) => format!(" Terbesar: {name} ({mb} MB)."),
                (Some(name), None) => format!(" Terbesar: {name}."),
                _ => String::new(),
            };
            let proc_hint_en = match (&input.top_ram_process, input.top_ram_mb) {
                (Some(name), Some(mb)) => format!(" Top consumer: {name} ({mb} MB)."),
                (Some(name), None) => format!(" Top consumer: {name}."),
                _ => String::new(),
            };
            suggestions.push(BlaySenseSuggestion {
                rule_id: "sense_ram_high".to_owned(),
                dedup_key: "sense_ram_high".to_owned(),
                kind: NotificationKind::System,
                priority: if ram >= 94.0 {
                    NotificationPriority::Critical
                } else {
                    NotificationPriority::Important
                },
                mood: MascotMood::HighRam,
                title_id: format!("RAM hampir penuh ({:.0}%)", ram),
                body_id: format!(
                    "Coba tinjau aplikasi atau tab browser yang makan banyak memori.{proc_hint_id}"
                ),
                title_en: format!("Memory usage is high ({:.0}%)", ram),
                body_en: format!("Consider reviewing memory-heavy apps or tabs.{proc_hint_en}"),
                target_tab: "overview".to_owned(),
                allow_sound: ram >= 94.0,
            });
        }
    }

    if let Some(cpu) = input.cpu_pct.filter(|v| v.is_finite()) {
        if cpu >= 85.0 {
            suggestions.push(BlaySenseSuggestion {
                rule_id: "sense_cpu_high".to_owned(),
                dedup_key: "sense_cpu_high".to_owned(),
                kind: NotificationKind::System,
                priority: if cpu >= 95.0 {
                    NotificationPriority::Critical
                } else {
                    NotificationPriority::Important
                },
                mood: MascotMood::HighCpu,
                title_id: format!("CPU sibuk berat ({:.0}%)", cpu),
                body_id: "Beban prosesor tinggi terus-terusan. Cek proses berat yang masih jalan."
                    .to_owned(),
                title_en: format!("Sustained high CPU load ({:.0}%)", cpu),
                body_en: "Processor has been busy for a while. Check background tasks.".to_owned(),
                target_tab: "overview".to_owned(),
                allow_sound: false,
            });
        }
    }

    if let Some(storage) = input.storage_pct.filter(|v| v.is_finite()) {
        if storage >= 88.0 {
            suggestions.push(BlaySenseSuggestion {
                rule_id: "sense_storage_high".to_owned(),
                dedup_key: "sense_storage_high".to_owned(),
                kind: NotificationKind::Storage,
                priority: if storage >= 95.0 {
                    NotificationPriority::Critical
                } else {
                    NotificationPriority::Important
                },
                mood: MascotMood::Concerned,
                title_id: format!("Storage hampir penuh ({:.0}%)", storage),
                body_id: "Ruang penyimpanan makin sempit. Tinjau file besar atau cache lama."
                    .to_owned(),
                title_en: format!("Storage is almost full ({:.0}%)", storage),
                body_en: "Free space is running low. Review large files or old caches.".to_owned(),
                target_tab: "overview".to_owned(),
                allow_sound: storage >= 95.0,
            });
        }
    }

    if let Some(batt) = input.battery_pct.filter(|v| v.is_finite()) {
        let on_battery = !input.battery_charging.unwrap_or(false);
        if on_battery && batt <= 20.0 {
            let critical = batt <= 10.0;
            suggestions.push(BlaySenseSuggestion {
                rule_id: if critical {
                    "sense_battery_critical".to_owned()
                } else {
                    "sense_battery_low".to_owned()
                },
                dedup_key: if critical {
                    "sense_battery_critical".to_owned()
                } else {
                    "sense_battery_low".to_owned()
                },
                kind: NotificationKind::Battery,
                priority: if critical {
                    NotificationPriority::Critical
                } else {
                    NotificationPriority::Important
                },
                mood: MascotMood::LowBattery,
                title_id: format!("Baterai tinggal {:.0}%", batt),
                body_id: if critical {
                    "Segera colok charger biar kerjaan nggak ikut padam mendadak!"
                } else {
                    "Mulai cari colokan sebelum baterai makin kritis."
                }
                .to_owned(),
                title_en: format!("Battery at {:.0}%", batt),
                body_en: if critical {
                    "Plug in your charger right away to avoid sudden shutdown!"
                } else {
                    "Consider plugging in soon before battery gets critical."
                }
                .to_owned(),
                target_tab: "overview".to_owned(),
                allow_sound: critical,
            });
        }
    }

    // 2. Focus celebration & Break reminder
    if input.pomodoro_just_finished {
        suggestions.push(BlaySenseSuggestion {
            rule_id: "sense_focus_completed".to_owned(),
            dedup_key: format!("sense_focus_completed_{}", input.now_unix / 60),
            kind: NotificationKind::Focus,
            priority: NotificationPriority::Important,
            mood: MascotMood::Celebrating,
            title_id: "Sesi Fokus kelar! Mantap!".to_owned(),
            body_id: "Ambil jeda sebentar, regangkan bahu, dan minum air dulu.".to_owned(),
            title_en: "Focus session complete! Nice work!".to_owned(),
            body_en: "Take a short breather, stretch your shoulders, and grab water.".to_owned(),
            target_tab: "focus".to_owned(),
            allow_sound: true,
        });
    } else if input.break_interval_secs > 0
        && input.active_since_break_secs >= input.break_interval_secs
        && input.wellbeing_state == WellbeingState::Active
    {
        let mins = input.active_since_break_secs / 60;
        suggestions.push(BlaySenseSuggestion {
            rule_id: "sense_break_due".to_owned(),
            dedup_key: "sense_break_due".to_owned(),
            kind: NotificationKind::Break,
            priority: NotificationPriority::Important,
            mood: MascotMood::BreakTime,
            title_id: format!("Udah {mins} menit nonstop di layar"),
            body_id: "Istirahatkan mata 5 menit atau klik Rehat biar pikiran fresh lagi."
                .to_owned(),
            title_en: format!("{mins} minutes nonstop on screen"),
            body_en: "Rest your eyes for 5 minutes or open Break Sanctuary to recharge.".to_owned(),
            target_tab: "focus".to_owned(),
            allow_sound: true,
        });
    }

    // 3. Smart Weather Companion signals
    if let Some(code) = input.weather_extreme_code.as_deref() {
        suggestions.push(BlaySenseSuggestion {
            rule_id: format!("sense_weather_extreme_{code}"),
            dedup_key: format!("sense_weather_extreme_{code}"),
            kind: NotificationKind::Weather,
            priority: NotificationPriority::Critical,
            mood: MascotMood::Rainy,
            title_id: "Peringatan cuaca ekstrem!".to_owned(),
            body_id: "Terdeteksi potensi badai / cuaca ekstrem di lokasimu. Tetap aman di dalam."
                .to_owned(),
            title_en: "Extreme weather alert!".to_owned(),
            body_en: "Severe weather or thunderstorm detected in your area. Stay safe indoors."
                .to_owned(),
            target_tab: "weather".to_owned(),
            allow_sound: true,
        });
    } else if input.weather_raining_now {
        suggestions.push(BlaySenseSuggestion {
            rule_id: "sense_weather_rain_now".to_owned(),
            dedup_key: "sense_weather_rain_now".to_owned(),
            kind: NotificationKind::Weather,
            priority: NotificationPriority::Normal,
            mood: MascotMood::Rainy,
            title_id: "Hujan mulai turun di luar".to_owned(),
            body_id: "Hujan mulai turun. Cocok buat ditemani kopi hangat!".to_owned(),
            title_en: "It's raining outside".to_owned(),
            body_en: "Rain has started. Perfect weather for a warm cup of coffee.".to_owned(),
            target_tab: "weather".to_owned(),
            allow_sound: false,
        });
    } else if let Some(prob) = input.weather_rain_prob_pct {
        if prob >= 60 {
            suggestions.push(BlaySenseSuggestion {
                rule_id: "sense_weather_rain_soon".to_owned(),
                dedup_key: "sense_weather_rain_soon".to_owned(),
                kind: NotificationKind::Weather,
                priority: if prob >= 80 {
                    NotificationPriority::Important
                } else {
                    NotificationPriority::Normal
                },
                mood: MascotMood::Rainy,
                title_id: format!("Peluang hujan {prob}% hari ini"),
                body_id: "Sebentar lagi berpotensi hujan, jangan lupa bawa payung!".to_owned(),
                title_en: format!("{prob}% chance of rain soon"),
                body_en: "Rain is likely ahead—don't forget an umbrella!".to_owned(),
                target_tab: "weather".to_owned(),
                allow_sound: false,
            });
        }
    } else if let Some(temp) = input.weather_temp_c {
        if temp >= 33.0 {
            suggestions.push(BlaySenseSuggestion {
                rule_id: "sense_weather_hot".to_owned(),
                dedup_key: "sense_weather_hot".to_owned(),
                kind: NotificationKind::Weather,
                priority: NotificationPriority::Low,
                mood: MascotMood::Relaxed,
                title_id: format!("Cuaca lagi terik ({:.0}°C)", temp),
                body_id: "Cuaca lagi panas, jangan lupa minum air putih ya.".to_owned(),
                title_en: format!("It's pretty hot outside ({:.0}°C)", temp),
                body_en: "Warm weather out there—remember to stay hydrated.".to_owned(),
                target_tab: "weather".to_owned(),
                allow_sound: false,
            });
        }
    }

    // 4. Prayer & Ramadan Companion signals
    if let Some(alert) = &input.prayer_alert {
        let mins = alert.minutes_until;
        suggestions.push(BlaySenseSuggestion {
            rule_id: alert.rule_id.clone(),
            dedup_key: alert.rule_id.clone(),
            kind: NotificationKind::Prayer,
            priority: NotificationPriority::Important,
            mood: MascotMood::Relaxed,
            title_id: if mins == 0 {
                format!("Sudah masuk waktu {}", alert.prayer_name)
            } else {
                format!("{mins} menit lagi masuk waktu {}", alert.prayer_name)
            },
            body_id: if alert.is_ramadan_event {
                format!(
                    "Siap-siap untuk {}. Semoga lancar ibadahnya.",
                    alert.prayer_name
                )
            } else {
                format!(
                    "{mins} menit lagi masuk waktu {}. Yuk, persiapkan diri.",
                    alert.prayer_name
                )
            },
            title_en: if mins == 0 {
                format!("It's time for {}", alert.prayer_name)
            } else {
                format!("{mins} min until {}", alert.prayer_name)
            },
            body_en: format!(
                "{mins} minutes until {}. Take a moment to get ready.",
                alert.prayer_name
            ),
            target_tab: "prayer".to_owned(),
            allow_sound: true,
        });
    }

    if input.fasting_sunnah_today {
        suggestions.push(BlaySenseSuggestion {
            rule_id: "sense_prayer_sunnah_fasting".to_owned(),
            dedup_key: "sense_prayer_sunnah_fasting".to_owned(),
            kind: NotificationKind::Prayer,
            priority: NotificationPriority::Low,
            mood: MascotMood::Happy,
            title_id: "Pengingat Puasa Sunnah Senin/Kamis".to_owned(),
            body_id: "Hari ini jadwal puasa sunnah. Semoga diberi kelancaran dan keberkahan."
                .to_owned(),
            title_en: "Monday/Thursday Sunnah Fasting".to_owned(),
            body_en: "Today is a Sunnah fasting day. Wishing you an easy and peaceful fast."
                .to_owned(),
            target_tab: "prayer".to_owned(),
            allow_sound: false,
        });
    }

    // 5. Daily Life Reminders
    for due in &input.due_reminders {
        let prio = match due.kind.as_str() {
            "sleep" | "meal" | "break" => NotificationPriority::Important,
            _ => NotificationPriority::Normal,
        };
        suggestions.push(BlaySenseSuggestion {
            rule_id: format!("sense_reminder_{}", due.id),
            dedup_key: format!("sense_reminder_{}", due.id),
            kind: NotificationKind::Reminder,
            priority: prio,
            mood: if due.kind == "sleep" {
                MascotMood::Sleepy
            } else if due.kind == "break" || due.kind == "stretch" {
                MascotMood::BreakTime
            } else {
                MascotMood::Happy
            },
            title_id: due.title.clone(),
            body_id: "Pengingat harian dari Blay. Bisa klik tunda kalau masih nanggung.".to_owned(),
            title_en: due.title.clone(),
            body_en: "Daily reminder from Blay. Snooze it if you're mid-task.".to_owned(),
            target_tab: "life".to_owned(),
            allow_sound: due.sound_enabled,
        });
    }

    // 6. Developer Companion alerts
    for dev in &input.dev_alerts {
        let detail_id = match (dev.memory_mb, dev.uptime_hours) {
            (Some(mb), Some(h)) => format!("pakai {mb} MB RAM & jalan {h} jam"),
            (Some(mb), None) => format!("pakai {mb} MB RAM"),
            (None, Some(h)) => format!("sudah jalan {h} jam"),
            (None, None) => "butuh dicek".to_owned(),
        };
        let detail_en = match (dev.memory_mb, dev.uptime_hours) {
            (Some(mb), Some(h)) => format!("using {mb} MB RAM & running {h}h"),
            (Some(mb), None) => format!("using {mb} MB RAM"),
            (None, Some(h)) => format!("running for {h}h"),
            (None, None) => "worth checking".to_owned(),
        };
        suggestions.push(BlaySenseSuggestion {
            rule_id: format!("sense_dev_container_{}", dev.container_name),
            dedup_key: format!("sense_dev_container_{}", dev.container_name),
            kind: NotificationKind::Developer,
            priority: NotificationPriority::Normal,
            mood: MascotMood::Concerned,
            title_id: format!("Container `{}` masih aktif", dev.container_name),
            body_id: format!(
                "Container ini {detail_id}. Kalau lagi nganggur, bisa dihentikan di tab Developer."
            ),
            title_en: format!("Container `{}` is still running", dev.container_name),
            body_en: format!(
                "This container is {detail_en}. Stop it manually in Developer tab if idle."
            ),
            target_tab: "developer".to_owned(),
            allow_sound: false,
        });
    }

    // Sort highest priority first, stable by rule_id
    suggestions.sort_by(|a, b| {
        b.priority
            .rank()
            .cmp(&a.priority.rank())
            .then_with(|| a.rule_id.cmp(&b.rule_id))
    });

    let mood = select_mascot_mood(input, &suggestions);

    BlaySenseEvaluation { mood, suggestions }
}

fn select_mascot_mood(input: &BlaySenseInput, suggestions: &[BlaySenseSuggestion]) -> MascotMood {
    // 1. Computer idle / asleep -> sleeping mascot
    if matches!(
        input.wellbeing_state,
        WellbeingState::Idle | WellbeingState::Locked | WellbeingState::Asleep
    ) {
        return MascotMood::Sleepy;
    }
    // 2. Focus celebration right after Pomodoro completion
    if input.pomodoro_just_finished {
        return MascotMood::Celebrating;
    }
    // 3. Hardware alerts take immediate visual priority
    if input
        .battery_pct
        .is_some_and(|b| b <= 20.0 && !input.battery_charging.unwrap_or(false))
    {
        return MascotMood::LowBattery;
    }
    if input.temp_c.is_some_and(|t| t >= 82.0) {
        return MascotMood::Concerned;
    }
    if input.ram_pct.is_some_and(|r| r >= 88.0) {
        return MascotMood::HighRam;
    }
    if input.cpu_pct.is_some_and(|c| c >= 85.0) {
        return MascotMood::HighCpu;
    }
    // 4. Break time due
    if input.break_interval_secs > 0 && input.active_since_break_secs >= input.break_interval_secs {
        return MascotMood::BreakTime;
    }
    // 5. Active Focus / Pomodoro mode
    if input.activity_mode == ActivityMode::Fokus || input.pomodoro_active {
        return MascotMood::Focus;
    }
    // 6. Rainy weather -> mascot holds umbrella!
    if input.weather_raining_now || input.weather_rain_prob_pct.is_some_and(|p| p >= 70) {
        return MascotMood::Rainy;
    }
    // 7. Any critical/important suggestion mood
    if let Some(top) = suggestions.first() {
        if top.priority.rank() >= NotificationPriority::Important.rank() {
            return top.mood;
        }
    }
    // 8. Default calm/happy in Santai mode
    if input.activity_mode == ActivityMode::Santai {
        MascotMood::Relaxed
    } else {
        MascotMood::Happy
    }
}

/// Checks whether a local minute-of-day falls inside `[start_hhmm, end_hhmm)`
/// with proper wrap-around across midnight (e.g., `22:30`..`06:30`).
pub fn is_in_quiet_hours(local_minute_of_day: u16, start_hhmm: &str, end_hhmm: &str) -> bool {
    let (Some(start), Some(end)) = (parse_hhmm_minutes(start_hhmm), parse_hhmm_minutes(end_hhmm))
    else {
        return false;
    };
    if start == end {
        return false;
    }
    if start < end {
        local_minute_of_day >= start && local_minute_of_day < end
    } else {
        local_minute_of_day >= start || local_minute_of_day < end
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateDecision {
    Deliver { with_sound: bool },
    Suppress(&'static str),
}

/// Stateful deduplication, cooldown, DND, quiet hours, and mode-aware filter.
#[derive(Debug, Default)]
pub struct NotificationGate {
    last_delivered_by_key: HashMap<String, i64>,
}

impl NotificationGate {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn should_deliver(
        &mut self,
        suggestion: &BlaySenseSuggestion,
        cfg: &NotificationIntelligenceConfig,
        mode: ActivityMode,
        os_dnd_active: bool,
        local_minute_of_day: u16,
        now_unix: i64,
    ) -> GateDecision {
        // 1. Frequency filter
        if cfg.mascot_frequency == MascotFrequency::Quiet
            && suggestion.priority == NotificationPriority::Low
        {
            return GateDecision::Suppress("quiet_frequency");
        }

        // 2. DND check (only Critical hardware/extreme weather bypasses DND silently)
        let dnd = cfg.dnd_enabled || os_dnd_active;
        if dnd && suggestion.priority != NotificationPriority::Critical {
            return GateDecision::Suppress("dnd");
        }

        // 3. Quiet hours check
        let in_quiet = cfg.quiet_hours_enabled
            && is_in_quiet_hours(
                local_minute_of_day,
                &cfg.quiet_start_hhmm,
                &cfg.quiet_end_hhmm,
            );
        if in_quiet
            && matches!(
                suggestion.priority,
                NotificationPriority::Low | NotificationPriority::Normal
            )
        {
            return GateDecision::Suppress("quiet_hours");
        }

        // 4. Focus mode suppression (suppresses non-important noise)
        if mode == ActivityMode::Fokus {
            match suggestion.priority {
                NotificationPriority::Low | NotificationPriority::Normal => {
                    return GateDecision::Suppress("focus_mode");
                }
                NotificationPriority::Important if !cfg.allow_important_in_focus => {
                    return GateDecision::Suppress("focus_mode_strict");
                }
                _ => {}
            }
        }

        // 5. Cooldown & deduplication per dedup_key
        let base_cooldown_secs = i64::from(cfg.cooldown_minutes.max(1)) * 60;
        let effective_cooldown = match cfg.mascot_frequency {
            MascotFrequency::Quiet => base_cooldown_secs.saturating_mul(2),
            MascotFrequency::Balanced => base_cooldown_secs,
            MascotFrequency::Lively => (base_cooldown_secs / 2).max(180),
        };
        if let Some(&last_ts) = self.last_delivered_by_key.get(&suggestion.dedup_key) {
            if now_unix.saturating_sub(last_ts) < effective_cooldown {
                return GateDecision::Suppress("cooldown_dedup");
            }
        }

        self.last_delivered_by_key
            .insert(suggestion.dedup_key.clone(), now_unix);

        let with_sound = cfg.sound_enabled && suggestion.allow_sound && !dnd && !in_quiet;
        GateDecision::Deliver { with_sound }
    }

    pub fn dismiss_key(&mut self, dedup_key: &str, now_unix: i64) {
        self.last_delivered_by_key
            .insert(dedup_key.to_owned(), now_unix);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_rainy_sleepy_focus_and_hardware_moods_accurately() {
        let mut input = BlaySenseInput {
            now_unix: 1_700_000_000,
            activity_mode: ActivityMode::Santai,
            wellbeing_state: WellbeingState::Active,
            ..Default::default()
        };
        assert_eq!(evaluate_blay_sense(&input).mood, MascotMood::Relaxed);

        input.weather_raining_now = true;
        assert_eq!(evaluate_blay_sense(&input).mood, MascotMood::Rainy);

        input.activity_mode = ActivityMode::Fokus;
        assert_eq!(evaluate_blay_sense(&input).mood, MascotMood::Focus);

        input.ram_pct = Some(91.0);
        assert_eq!(evaluate_blay_sense(&input).mood, MascotMood::HighRam);

        input.pomodoro_just_finished = true;
        assert_eq!(evaluate_blay_sense(&input).mood, MascotMood::Celebrating);

        input.wellbeing_state = WellbeingState::Idle;
        assert_eq!(evaluate_blay_sense(&input).mood, MascotMood::Sleepy);
    }

    #[test]
    fn quiet_hours_handles_midnight_wrap_and_daytime_ranges() {
        // 22:30 -> 06:30 wrap
        assert!(is_in_quiet_hours(23 * 60, "22:30", "06:30"));
        assert!(is_in_quiet_hours(5 * 60 + 30, "22:30", "06:30"));
        assert!(!is_in_quiet_hours(14 * 60, "22:30", "06:30"));
        assert!(!is_in_quiet_hours(6 * 60 + 30, "22:30", "06:30"));

        // 13:00 -> 15:00 daytime
        assert!(is_in_quiet_hours(14 * 60, "13:00", "15:00"));
        assert!(!is_in_quiet_hours(16 * 60, "13:00", "15:00"));
    }

    #[test]
    fn notification_gate_enforces_focus_mode_dnd_and_dedup_cooldown() {
        let mut gate = NotificationGate::new();
        let cfg = NotificationIntelligenceConfig {
            cooldown_minutes: 15,
            quiet_hours_enabled: true,
            quiet_start_hhmm: "22:00".to_owned(),
            quiet_end_hhmm: "07:00".to_owned(),
            ..Default::default()
        };
        let normal = BlaySenseSuggestion {
            rule_id: "sense_weather_rain_now".to_owned(),
            dedup_key: "sense_weather_rain_now".to_owned(),
            kind: NotificationKind::Weather,
            priority: NotificationPriority::Normal,
            mood: MascotMood::Rainy,
            title_id: "Hujan".to_owned(),
            body_id: "Bawa payung".to_owned(),
            title_en: "Rain".to_owned(),
            body_en: "Bring umbrella".to_owned(),
            target_tab: "weather".to_owned(),
            allow_sound: true,
        };

        // Suppressed in Focus mode
        assert_eq!(
            gate.should_deliver(&normal, &cfg, ActivityMode::Fokus, false, 12 * 60, 1000),
            GateDecision::Suppress("focus_mode")
        );

        // Delivered in Santai mode during daytime
        assert_eq!(
            gate.should_deliver(&normal, &cfg, ActivityMode::Santai, false, 12 * 60, 1000),
            GateDecision::Deliver { with_sound: true }
        );

        // Deduplicated within 15-minute cooldown
        assert_eq!(
            gate.should_deliver(&normal, &cfg, ActivityMode::Santai, false, 12 * 60, 1300),
            GateDecision::Suppress("cooldown_dedup")
        );

        // Delivered again after cooldown expires
        assert_eq!(
            gate.should_deliver(&normal, &cfg, ActivityMode::Santai, false, 12 * 60, 2000),
            GateDecision::Deliver { with_sound: true }
        );

        // Suppressed during quiet hours
        assert_eq!(
            gate.should_deliver(&normal, &cfg, ActivityMode::Santai, false, 23 * 60, 4000),
            GateDecision::Suppress("quiet_hours")
        );
    }
}
