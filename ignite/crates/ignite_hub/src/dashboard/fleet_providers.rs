//! Provider settings, plan windows and CLI probe reports on the Fleet page.
#![allow(clippy::format_collect)]

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use rusqlite::Connection;

use ignite_core::capacity::ProviderCapacity;
use ignite_core::config::PoolConfig;
use ignite_core::fleet::{FleetMachine, FleetView, ProviderSample, ProviderSetting};
use ignite_core::plan_usage::{Hold, is_monthly, pace_line, paced_reset, parse_resets_at};
use ignite_core::protocol::cloud::CloudProvider;
use ignite_core::time::Timestamp;
use ignite_store::hub::rows::Machine;

use super::components::{self as c, esc};
use super::data::ReadError;
use super::fleet_cloud;
use super::quota::claude_accounts;

pub(super) fn section(
    conn: &Connection,
    view: &FleetView,
    machines: &[Machine],
    pool: Option<&PoolConfig>,
    editable: bool,
    now: Timestamp,
) -> Result<String, ReadError> {
    let mut names = view
        .settings
        .providers
        .keys()
        .cloned()
        .collect::<BTreeSet<_>>();
    names.extend(claude_accounts(pool).into_iter().map(str::to_owned));
    if view.cloud.is_some() {
        // Their blocks hold the only controls for the cloud policy's session caps.
        names.extend([CloudProvider::Claude, CloudProvider::Codex].map(|p| p.as_str().to_owned()));
    }
    names.extend(
        view.settings
            .reservations
            .iter()
            .flatten()
            .map(|(n, _)| n.clone()),
    );
    for machine in machines {
        let apps: Vec<String> = serde_json::from_str(&machine.cli_apps)
            .map_err(|error| ReadError(error.to_string()))?;
        names.extend(apps);
    }
    let providers: BTreeMap<_, _> = names
        .iter()
        .map(|name| (name.as_str(), view.settings.provider(name)))
        .collect();
    let total_share: f64 = providers
        .values()
        .map(|setting| enabled_share(*setting))
        .sum();
    let counts = worker_counts(conn)?;
    let total_workers: f64 = counts.values().copied().map(f64::from).sum();
    let body = if providers.is_empty() {
        c::empty("No providers configured or reported.")
    } else {
        c::rows(providers.iter().map(|(&name, &setting)| {
            let fraction = if total_share > 0.0 {
                enabled_share(setting) / total_share
            } else {
                0.0
            };
            let share = if setting.enabled && setting.share == 0 {
                "Off".to_owned()
            } else if setting.enabled && setting.fallback {
                "Fallback".to_owned()
            } else {
                percent(fraction * 100.0)
            };
            let running = counts.get(name).copied().unwrap_or_default();
            let workers = format!("{running} of {} by share", decimal(total_workers * fraction));
            let cap = fleet_cloud::session_cap(name, view, editable);
            let controls = settings_fields(name, setting, &share, workers, cap, editable);
            let reserved = view.settings.reservation(name).map_or_else(String::new, |label| {
                c::meta(&[("Reserved for".to_owned(), esc(label))])
            });
            let holds = hold_rows(name, setting, view, &providers);
            let usage = usage_rows(name, setting, &view.usage, now);
            let probes = probe_rows(name, &view.machines);
            format!(
                r#"<div class="c-fleet-provider" data-fleet-provider="{name}"><h3 class="c-fleet-provider-title">{name}</h3>{controls}{reserved}{holds}{usage}{probes}</div>"#,
                name = esc(name)
            )
        }))
    };
    Ok(c::section("Providers", &body, None, Some("providers"), 2))
}

/// A fallback provider's share counts only against other fallbacks, so it takes no part of the
/// mix that the percentages describe.
fn enabled_share(setting: ProviderSetting) -> f64 {
    if setting.enabled && !setting.fallback {
        f64::from(setting.share)
    } else {
        0.0
    }
}

fn decimal(value: f64) -> String {
    let rounded = format!("{value:.1}");
    rounded.strip_suffix(".0").unwrap_or(&rounded).to_owned()
}

fn percent(value: f64) -> String {
    if value > 0.0 && value < 0.05 {
        "&lt;0.1%".to_owned()
    } else {
        format!("{}%", decimal(value))
    }
}

fn worker_counts(conn: &Connection) -> Result<BTreeMap<String, u32>, ReadError> {
    // Older claims have no recorded provider. Use the worker still reporting that ticket.
    let mut query = conn.prepare(
        "SELECT COALESCE(t.provider, w.app) AS provider, COUNT(*)
         FROM tickets t LEFT JOIN workers w
           ON w.machine = t.machine AND w.session = t.session AND w.ticket = t.id AND w.role = 'worker'
         WHERE t.status = 'in_progress' AND COALESCE(t.provider, w.app) IS NOT NULL
         GROUP BY COALESCE(t.provider, w.app)",
    )?;
    Ok(query
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<Result<_, _>>()?)
}

fn settings_fields(
    name: &str,
    setting: ProviderSetting,
    share_label: &str,
    workers: String,
    cloud_cap: Option<String>,
    editable: bool,
) -> String {
    let ProviderSetting {
        enabled,
        share,
        stop_percent,
        five_hour_stop_percent: _,
        ignore_usage_threshold,
        pace,
        fallback,
        monthly_dollars,
        cloud_sessions: _,
    } = setting;
    let five_hour_stop = setting.five_hour_stop();
    let state = if enabled { "On" } else { "Off" };
    let (state, share, fallback, five_hour, weekly, usage_policy, pacing, monthly) = if editable {
        let name = esc(name);
        let checked = if enabled { " checked" } else { "" };
        let fallback_checked = if fallback { " checked" } else { "" };
        let pace_checked = if pace { " checked" } else { "" };
        let (ignore_checked, threshold_readonly) = if ignore_usage_threshold {
            (" checked", " readonly")
        } else {
            ("", "")
        };
        (
            format!(
                r#"<label class="c-fleet-switch"><input type="checkbox" role="switch" autocomplete="off" data-fleet-field="enabled" aria-label="{name} enabled"{checked}>{state}</label>"#
            ),
            format!(
                r#"<div class="c-edit-form"><input type="number" autocomplete="off" data-fleet-field="share" aria-label="{name} share" min="0" max="1000" step="1" required value="{share}"></div>"#
            ),
            format!(
                r#"<label class="c-fleet-switch"><input type="checkbox" autocomplete="off" data-fleet-field="fallback" aria-label="{name} fallback"{fallback_checked}>Only as fallback</label>"#
            ),
            format!(
                r#"<div class="c-edit-form"><input type="number" autocomplete="off" data-fleet-field="five_hour_stop_percent" aria-label="{name} 5-hour stop percentage" min="1" max="100" step="1" required value="{five_hour_stop}"{threshold_readonly}></div>"#
            ),
            format!(
                r#"<div class="c-edit-form"><input type="number" autocomplete="off" data-fleet-field="stop_percent" aria-label="{name} weekly stop percentage" min="1" max="100" step="1" required value="{stop_percent}"{threshold_readonly}></div>"#
            ),
            format!(
                r#"<label class="c-fleet-switch"><input type="checkbox" autocomplete="off" data-fleet-field="ignore_usage_threshold" aria-label="{name} continue past usage threshold"{ignore_checked}>Continue past threshold</label>"#
            ),
            format!(
                r#"<label class="c-fleet-switch"><input type="checkbox" autocomplete="off" data-fleet-field="pace" aria-label="{name} pace over the week"{pace_checked}>Pace over the week</label>"#
            ),
            format!(
                r#"<div class="c-edit-form"><input type="number" autocomplete="off" data-fleet-field="monthly_dollars" aria-label="{name} monthly budget in dollars, 0 for none" min="0" max="1000000" step="1" required value="{monthly_dollars}"></div>"#
            ),
        )
    } else {
        (
            state.to_owned(),
            share.to_string(),
            if fallback { "Only as fallback" } else { "No" }.to_owned(),
            format!("{five_hour_stop}%"),
            format!("{stop_percent}%"),
            if ignore_usage_threshold {
                "Continue past threshold"
            } else {
                "Stop at threshold"
            }
            .to_owned(),
            if pace { "Paced over the week" } else { "Off" }.to_owned(),
            monthly_budget(monthly_dollars),
        )
    };
    let mut rows = vec![
        ("State".to_owned(), state),
        ("Share".to_owned(), share + &c::muted(share_label)),
        ("Fallback".to_owned(), fallback),
        ("5-hour stop".to_owned(), five_hour),
        ("Weekly stop".to_owned(), weekly),
        ("Usage policy".to_owned(), usage_policy),
        ("Weekly pacing".to_owned(), pacing),
        (
            "Monthly budget".to_owned(),
            if editable {
                monthly + &c::muted(&monthly_budget(monthly_dollars))
            } else {
                monthly
            },
        ),
        ("Workers now".to_owned(), workers),
    ];
    if let Some(cap) = cloud_cap {
        rows.insert(1, ("Cloud session cap".to_owned(), cap));
    }
    c::meta(&rows)
}

/// A monthly dollar budget in words: "$200 a month", or "None" for zero.
fn monthly_budget(dollars: u32) -> String {
    if dollars == 0 {
        "None".to_owned()
    } else {
        format!("${dollars} a month")
    }
}

fn hold_rows(
    name: &str,
    setting: ProviderSetting,
    view: &FleetView,
    providers: &BTreeMap<&str, ProviderSetting>,
) -> String {
    let Some(holds) = view.holds.get(name) else {
        return String::new();
    };
    let windows = holds
        .iter()
        .map(|hold| {
            let window = format!("{} at {}", esc(&hold.label), percent(hold.percent_used));
            let message = match (hold.pace, &hold.resets_at) {
                (Some(pace), _) => format!(
                    "Held until {}: {window}, {} allowed by now",
                    c::time(Some(&pace.opens_at.to_string()), "Unknown"),
                    percent(pace.allowed_percent)
                ),
                (None, Some(at)) => format!("Held until {}: {window}", reset_time(at)),
                (None, None) => format!("Held: {window} (reset unknown)"),
            };
            format!(r#"<p><span class="c-dot c-tone-amber"><span>{message}</span></span></p>"#)
        })
        .collect::<String>();
    let failover = if enabled_share(setting) > 0.0 {
        let whole_provider = holds.iter().any(|hold| hold.family.is_none());
        let takers = |fallback: bool| {
            providers
                .iter()
                .filter(|&(&other, setting)| {
                    other != name
                        && setting.takes_work()
                        && setting.fallback == fallback
                        && can_take_work(view.holds.get(other).map(Vec::as_slice), holds)
                })
                .map(|(name, _)| esc(name))
                .collect::<Vec<_>>()
        };
        // Dispatch turns to a fallback provider only when no other provider can take the work.
        let mut available = takers(false);
        if available.is_empty() {
            available = takers(true);
        }
        let message = if available.is_empty() {
            "No other provider can take the held work.".to_owned()
        } else {
            let work = if whole_provider {
                "Share"
            } else {
                "Affected work"
            };
            format!("{work} can go to {}.", available.join(", "))
        };
        format!("<p>{message}</p>")
    } else {
        String::new()
    };
    format!(r#"<div class="c-fleet-holds">{windows}{failover}</div>"#)
}

fn can_take_work(other: Option<&[Hold]>, held: &[Hold]) -> bool {
    other.is_none_or(|other| {
        !other.iter().any(|hold| hold.family.is_none())
            && held.iter().any(|window| {
                window.family.is_none() || !other.iter().any(|hold| hold.family == window.family)
            })
    })
}

fn reset_time(at: &str) -> String {
    let at = parse_resets_at(at).map_or_else(|| at.to_owned(), |stamp| stamp.to_string());
    c::time(Some(&at), "Unknown")
}

fn usage_rows(
    name: &str,
    setting: ProviderSetting,
    samples: &[ProviderSample],
    now: Timestamp,
) -> String {
    let windows: Vec<_> = samples
        .iter()
        .filter(|sample| sample.provider == name)
        .filter_map(|sample| usage_row(sample, setting, now))
        .collect();
    let body = if windows.is_empty() {
        c::muted("No usage reported")
    } else {
        c::rows(windows)
    };
    c::subsection("Plan usage", &body, None, 4)
}

pub(super) fn usage_row(
    sample: &ProviderSample,
    setting: ProviderSetting,
    now: Timestamp,
) -> Option<String> {
    let name = sample.label.as_deref()?;
    let label = esc(name);
    // A dollar budget holds whatever the usage policy says (see `provider_usage::Usage::read`).
    let stop = (!setting.ignore_usage_threshold || is_monthly(name))
        .then(|| setting.stop_percent_for(name));
    // The line a paced week may not run far ahead of, drawn beside the stop percentage.
    let allowed = stop
        .filter(|_| setting.pace && !setting.ignore_usage_threshold)
        .and_then(|stop| {
            let reset = paced_reset(name, sample.resets_at.as_deref(), now)?;
            Some(pace_line(stop, reset, now))
        });
    let usage = sample.percent_used.filter(|used| used.is_finite()).map_or_else(
        || c::muted("Usage unavailable"),
        |used| {
            let fill = used.clamp(0.0, 100.0);
            let (mut description, mut markers) = (String::new(), String::new());
            if let Some(stop) = stop {
                description = format!(", stop at {stop}%");
                markers = format!("--fleet-stop:{stop}%");
            }
            if let Some(allowed) = allowed {
                let _ = write!(description, ", {allowed:.0}% allowed by now");
                let _ = write!(markers, ";--fleet-pace:{allowed:.1}%");
            }
            if !markers.is_empty() {
                markers = format!(r#" style="{markers}""#);
            }
            format!(
                r#"<span class="c-progress" role="meter" aria-label="{label} usage{description}" aria-valuenow="{fill}" aria-valuemin="0" aria-valuemax="100"><span class="c-progress-track c-fleet-meter"{markers}><span class="c-progress-fill" style="width:{fill}%"></span></span>{}</span>"#,
                percent(used),
            )
        },
    );
    let reset = sample.resets_at.as_deref().map_or_else(
        || c::muted("Reset unknown"),
        |at| format!("Resets {}", reset_time(at)),
    );
    // The monthly window's note says what the percentage is of, such as "$142.10 of $200".
    let spent = match &sample.note {
        Some(note) if is_monthly(sample.label.as_deref()?) => c::muted(note),
        _ => String::new(),
    };
    Some(c::row(
        &format!("<span>{label}</span>{usage}{spent}"),
        &reset,
        None,
    ))
}

fn probe_label(provider: Option<&ProviderCapacity>) -> String {
    match provider {
        Some(provider) if provider.hold_reason.is_some() => {
            esc(provider.hold_reason.as_deref().unwrap_or_default())
        }
        Some(provider) if provider.probed => "CLI answered".to_owned(),
        Some(_) => "No probe response".to_owned(),
        None => c::muted("Not reported"),
    }
}

fn probe_rows(name: &str, machines: &[FleetMachine]) -> String {
    let body = if machines.is_empty() {
        c::muted("No machines registered")
    } else {
        c::rows(machines.iter().map(|machine| {
            let provider = machine.capacity.as_ref().and_then(|report| {
                report
                    .providers
                    .iter()
                    .find(|provider| provider.name == name)
            });
            c::row(&esc(&machine.name), &probe_label(provider), None)
        }))
    };
    c::subsection("CLI probes", &body, None, 4)
}
