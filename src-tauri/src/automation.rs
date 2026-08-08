use crate::config::RuleKind;
use crate::state::AppState;
use crate::system;
use chrono::{Datelike, Timelike};
use tauri::{Emitter, Manager};
use std::time::{Duration, Instant};

pub fn spawn(app: tauri::AppHandle) {
    std::thread::Builder::new()
        .name("hyperwin-automation".into())
        .spawn(move || loop {
            std::thread::sleep(Duration::from_secs(3));
            tick(&app);
        })
        .expect("failed to spawn automation thread");
}

fn parse_minutes(hhmm: &str) -> Option<u32> {
    let (h, m) = hhmm.split_once(':')?;
    let h: u32 = h.trim().parse().ok()?;
    let m: u32 = m.trim().parse().ok()?;
    if h > 23 || m > 59 {
        return None;
    }
    Some(h * 60 + m)
}

fn cooldown_ok(state: &tauri::State<AppState>, rule_id: &str, cooldown_secs: u64) -> bool {
    let mut map = state.automation_last_fire.lock().unwrap();
    let now = Instant::now();
    if let Some(last) = map.get(rule_id) {
        if now.duration_since(*last).as_secs() < cooldown_secs.max(1) {
            return false;
        }
    }
    map.insert(rule_id.to_string(), now);
    true
}

fn tick(app: &tauri::AppHandle) {
    let state = app.state::<AppState>();

    let enabled = {
        let cfg = state.config.lock().unwrap();
        if !cfg.settings.automation_enabled {
            return;
        }
        cfg.automation.rules.clone()
    };
    if enabled.is_empty() {
        return;
    }

    let now = chrono::Local::now();
    let weekday = now.weekday().num_days_from_sunday() as u32;
    let minutes = now.hour() * 60 + now.minute();
    let today = now.year() as u32 * 1000 + now.ordinal();

    let fg = system::foreground_app();
    let battery = system::battery();

    for rule in &enabled {
        if !rule.enabled {
            continue;
        }
        let mut fire = false;

        match &rule.kind {
            RuleKind::Time { start, end, days } => {
                if !days.is_empty() && !days.contains(&weekday) {
                    continue;
                }
                let (Some(s), Some(e)) = (parse_minutes(start), parse_minutes(end)) else {
                    continue;
                };
                let in_window = if e > s {
                    minutes >= s && minutes < e
                } else {
                    minutes >= s || minutes < e
                };
                if !in_window {
                    continue;
                }
                let mut last_day = state.automation_last_day.lock().unwrap();
                if last_day.get(&rule.id).copied() == Some(today) {
                    continue;
                }
                last_day.insert(rule.id.clone(), today);
                fire = true;
            }
            RuleKind::AppFocus { apps } => {
                let fg = fg.as_deref().unwrap_or("");
                let hit = apps.iter().any(|a| a.trim().to_lowercase() == fg);
                if hit && cooldown_ok(&state, &rule.id, rule.cooldown_secs) {
                    fire = true;
                }
            }
            RuleKind::Battery { level_below } => {
                if battery.percent <= *level_below && cooldown_ok(&state, &rule.id, rule.cooldown_secs) {
                    fire = true;
                }
            }
        }

        if fire {
            let profile_id = rule.profile_id.clone();
            if let Err(e) = crate::actions::apply_profile(app, &profile_id) {
                eprintln!("[automation] failed to apply profile {profile_id}: {e}");
            }
            let _ = app.emit(
                "automation_triggered",
                serde_json::json!({ "ruleId": rule.id, "profileId": profile_id }),
            );
        }
    }
}
