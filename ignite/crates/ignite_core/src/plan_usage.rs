//! When the newest sample of a plan window reaches the provider's stop percentage, the hub
//! holds hand-offs until a lower sample arrives or the window resets. A window named for a
//! model family holds only hand-offs on models in that family.
//!
//! A paced provider is also held while a weekly window runs ahead of its pace line, which rises
//! evenly from 0 when the week starts to the stop percentage when it resets.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::shutdown::pacific_text;
use crate::time::Timestamp;

/// The default stop percentage of a provider.
pub const DEFAULT_HOLD_PERCENT: u32 = 99;

/// The label of the plan window that resets five hours after its first use. Every other window
/// a provider reports is a weekly one.
pub const FIVE_HOUR_LABEL: &str = "5-hour";

/// Whether the window labelled `label` is the 5-hour window rather than a weekly one.
pub fn is_five_hour(label: &str) -> bool {
    label == FIVE_HOUR_LABEL
}

/// The label of the window the hub derives for a provider with a monthly dollar budget
/// (`ProviderSetting::monthly_dollars`): the dollars its CLI turns cost since the start of the
/// UTC month, as a percentage of the budget. It has no `·`, so it holds every model.
pub const MONTHLY_LABEL: &str = "Monthly budget";

/// Whether the window labelled `label` is the hub's monthly dollar budget window.
pub fn is_monthly(label: &str) -> bool {
    label == MONTHLY_LABEL
}

/// How many points a paced window may run above its pace line before it is held.
pub const PACE_SLACK_PERCENT: f64 = 3.0;

/// The length of a weekly window.
const WEEK_MILLIS: i64 = 7 * 24 * 60 * 60 * 1000;

/// The use a week that resets at `resets_at` allows by `now`: 0 seven days before the reset,
/// rising evenly to `stop_percent` at the reset.
#[allow(clippy::cast_precision_loss)]
pub fn pace_line(stop_percent: u32, resets_at: Timestamp, now: Timestamp) -> f64 {
    let elapsed = now.millis() - (resets_at.millis() - WEEK_MILLIS);
    f64::from(stop_percent) * (elapsed as f64 / WEEK_MILLIS as f64).clamp(0.0, 1.0)
}

/// The reset of the week a pace line runs over, or `None` for a window that cannot be paced:
/// any window but a weekly one, and one without a readable reset time still to come.
pub fn paced_reset(label: &str, resets_at: Option<&str>, now: Timestamp) -> Option<Timestamp> {
    // Every weekly window's label starts so. A provider's other windows, such as a longer one
    // it names by its minutes, span no week to spread.
    if !label.starts_with("Weekly") {
        return None;
    }
    resets_at.and_then(parse_resets_at).filter(|&at| at > now)
}

/// The first whole minute at which the pace line plus [`PACE_SLACK_PERCENT`] has reached
/// `percent_used`.
#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
fn pace_opens_at(percent_used: f64, stop_percent: u32, resets_at: Timestamp) -> Timestamp {
    let share = (percent_used - PACE_SLACK_PERCENT) / f64::from(stop_percent);
    let opens = resets_at.millis() - WEEK_MILLIS + (share * WEEK_MILLIS as f64).ceil() as i64;
    // A whole clock minute, because that is all the printed time says.
    Timestamp::from_millis(opens.div_euclid(60_000) * 60_000 + 60_000)
}

/// Why a window below its stop percentage is held: it is ahead of its pace line.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pace {
    /// The pace line when the hold was computed.
    pub allowed_percent: f64,
    /// When the line plus [`PACE_SLACK_PERCENT`] reaches the window's use.
    pub opens_at: Timestamp,
}

/// One window of the plan whose newest sample holds hand-offs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hold {
    /// The window's label as `get_usage` reported it, such as "Weekly · all models".
    pub label: String,
    pub percent_used: f64,
    /// When the window resets, as `get_usage` reported it.
    pub resets_at: Option<String>,
    /// The model family the window counts, in lower case, or `None` for a window that counts
    /// every model.
    pub family: Option<String>,
    /// Set when the pace line holds the window, `None` when the stop percentage does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pace: Option<Pace>,
}

impl Hold {
    /// When the hold ends without a newer sample: when the pace line catches up with the use, or
    /// else when the window resets.
    pub fn ends_at(&self) -> Option<Timestamp> {
        self.pace
            .map(|pace| pace.opens_at)
            .or_else(|| self.resets_at.as_deref().and_then(parse_resets_at))
    }

    /// Whether the window holds a hand-off on the model `model_id` (such as `claude-opus-5-5`).
    pub fn holds_model(&self, model_id: &str) -> bool {
        self.family
            .as_ref()
            .is_none_or(|family| model_id.to_lowercase().contains(family.as_str()))
    }

    /// The hold in a few words, such as "Weekly · all models at 99%, resets 2026-11-24T08:00:00Z".
    /// A paced hold says instead why it holds and until when.
    pub fn describe(&self) -> String {
        if let Some(pace) = self.pace {
            return format!(
                "{}: {:.0}% used, {:.0}% allowed by now, opens at {}",
                self.label,
                self.percent_used,
                pace.allowed_percent,
                pacific_text(pace.opens_at)
            );
        }
        let mut text = format!("{} at {:.0}%", self.label, self.percent_used);
        if let Some(resets) = &self.resets_at {
            text.push_str(", resets ");
            text.push_str(resets);
        }
        text
    }
}

/// Find the actual model behind a ticket's tier for a usage-hold check. Older
/// offers lack model IDs, so use the tier name and Claude's historical defaults.
pub fn model_for_tier<'a>(
    provider: &str,
    tier: Option<&'a str>,
    model_ids: &'a BTreeMap<String, String>,
    default_model: Option<&'a str>,
) -> &'a str {
    if let Some(tier) = tier {
        let fallback = match (provider, tier) {
            ("claude", "light") => "sonnet",
            ("claude", "high") => "opus",
            _ => tier,
        };
        model_ids.get(tier).map_or(fallback, String::as_str)
    } else {
        default_model.unwrap_or(if provider == "claude" { "sonnet" } else { "" })
    }
}

/// The hold of one sample of a window, if it holds at `now`: its `resets_at` has not passed, and
/// its percentage is at or above `threshold` or, when the provider is `paced`, more than
/// [`PACE_SLACK_PERCENT`] above the pace line. A `resets_at` that cannot be read does not end the
/// hold, since a newer sample still can.
pub fn hold(
    label: &str,
    percent_used: Option<f64>,
    resets_at: Option<&str>,
    threshold: u32,
    paced: bool,
    now: Timestamp,
) -> Option<Hold> {
    let percent_used = percent_used?;
    if resets_at
        .and_then(parse_resets_at)
        .is_some_and(|at| at <= now)
    {
        return None;
    }
    let pace = if percent_used >= f64::from(threshold) {
        None
    } else {
        let reset = paced_reset(label, resets_at, now).filter(|_| paced)?;
        let allowed_percent = pace_line(threshold, reset, now);
        if percent_used <= allowed_percent + PACE_SLACK_PERCENT {
            return None;
        }
        Some(Pace {
            allowed_percent,
            opens_at: pace_opens_at(percent_used, threshold, reset),
        })
    };
    Some(Hold {
        label: label.to_owned(),
        percent_used,
        resets_at: resets_at.map(str::to_owned),
        family: family(label),
        pace,
    })
}

/// The model family a window's label names, in lower case: the first word after its `·`, unless
/// that part says "all". "Weekly · Fable" is `fable`; "Weekly · all models" and "5-hour" are
/// `None`.
pub fn family(label: &str) -> Option<String> {
    let (_, scope) = label.split_once('·')?;
    let word = scope.split_whitespace().next()?.to_lowercase();
    (word != "all").then_some(word)
}

/// A window's `resetsAt`: an ISO 8601 time ending in `Z` or in an offset such as `+00:00`, or
/// seconds or milliseconds since the Unix epoch.
pub fn parse_resets_at(text: &str) -> Option<Timestamp> {
    let text = text.trim().trim_matches('"');
    if let Ok(at) = Timestamp::parse(text) {
        return Some(at);
    }
    if let Ok(number) = text.parse::<f64>()
        && number.is_finite()
    {
        // Milliseconds pass 10^12 in 2001; seconds will not for thousands of years.
        let millis = if number > 1e12 {
            number
        } else {
            number * 1000.0
        };
        #[allow(clippy::cast_possible_truncation)]
        return Some(Timestamp::from_millis(millis as i64));
    }
    // An offset of `±HH:MM` after the time.
    let split = text.len().checked_sub(6)?;
    let (body, offset) = text.split_at_checked(split)?;
    let sign = match offset.as_bytes().first()? {
        b'+' => 1.0,
        b'-' => -1.0,
        _ => return None,
    };
    let (hours, minutes) = offset[1..].split_once(':')?;
    let offset_s =
        sign * (hours.parse::<f64>().ok()? * 3600.0 + minutes.parse::<f64>().ok()? * 60.0);
    let local = Timestamp::parse(&format!("{body}Z")).ok()?;
    Some(local.plus_seconds(-offset_s))
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: &str = "2026-11-20T12:00:00Z";

    fn now() -> Timestamp {
        Timestamp::parse(NOW).unwrap()
    }

    #[test]
    fn a_window_holds_at_the_threshold_until_it_resets() {
        let later = Some("2026-11-24T08:00:00Z");
        assert!(hold("5-hour", Some(98.9), later, 99, false, now()).is_none());
        let held = hold("5-hour", Some(99.0), later, 99, false, now()).unwrap();
        assert_eq!(held.family, None);
        assert!(
            hold(
                "5-hour",
                Some(100.0),
                Some("2026-11-20T11:59:59Z"),
                99,
                false,
                now()
            )
            .is_none()
        );
        assert!(hold("5-hour", Some(100.0), Some("soon"), 99, false, now()).is_some());
        assert!(hold("5-hour", None, later, 99, false, now()).is_none());
    }

    #[test]
    fn a_family_window_holds_only_its_family() {
        assert_eq!(family("Weekly · Fable"), Some("fable".to_owned()));
        assert_eq!(family("Weekly · all models"), None);
        assert_eq!(family("5-hour"), None);
        let fable = hold("Weekly · Fable", Some(99.5), None, 99, false, now()).unwrap();
        assert!(fable.holds_model("claude-fable-5-2"));
        assert!(!fable.holds_model("claude-opus-5-5"));
        let all = hold("Weekly · all models", Some(99.5), None, 99, false, now()).unwrap();
        assert!(all.holds_model("claude-opus-5-5"));
    }

    #[test]
    fn resets_at_reads_offsets_and_epochs() {
        let at = now();
        assert_eq!(parse_resets_at("2026-11-20T04:00:00-08:00"), Some(at));
        assert_eq!(parse_resets_at("2026-11-20T12:00:00+00:00"), Some(at));
        let seconds = at.millis() / 1000;
        assert_eq!(parse_resets_at(&seconds.to_string()), Some(at));
        assert_eq!(parse_resets_at(&at.millis().to_string()), Some(at));
        assert_eq!(parse_resets_at("tomorrow"), None);
    }

    #[test]
    fn the_pace_line_rises_evenly_to_the_stop_percentage() {
        let reset = now().plus_seconds(7.0 * 86_400.0);
        for (days, line) in [(0.0, 0.0), (1.0, 97.0 / 7.0), (3.5, 48.5), (7.0, 97.0)] {
            let at = now().plus_seconds(days * 86_400.0);
            assert!((pace_line(97, reset, at) - line).abs() < 1e-9, "day {days}");
        }
    }

    #[test]
    fn a_paced_week_holds_ahead_of_the_line_until_it_opens() {
        let reset = now().plus_seconds(7.0 * 86_400.0).to_string();
        let week = |used, at| {
            hold(
                "Weekly · all models",
                Some(used),
                Some(&reset),
                97,
                true,
                at,
            )
        };
        // The first hour after a reset allows the slack and little more.
        let hour = now().plus_seconds(3600.0);
        assert!(week(3.5, hour).is_none());
        let held = week(31.0, hour).unwrap();
        let opens = held.ends_at().unwrap();
        assert!(week(31.0, opens.plus_seconds(-60.0)).is_some());
        assert!(week(31.0, opens).is_none());
        // The last hour before a reset is still stopped by the stop percentage alone.
        let last = now().plus_seconds(7.0 * 86_400.0 - 3600.0);
        assert!(week(96.9, last).is_none());
        assert_eq!(week(97.0, last).unwrap().pace, None);
    }

    #[test]
    fn only_a_weekly_window_with_a_reset_to_come_is_paced() {
        let later = now().plus_seconds(6.0 * 86_400.0).to_string();
        let past = now().plus_seconds(-1.0).to_string();
        for (label, resets_at) in [
            (FIVE_HOUR_LABEL, Some(later.as_str())),
            (MONTHLY_LABEL, Some(later.as_str())),
            ("43200-minute", Some(later.as_str())),
            ("Weekly · all models", Some(past.as_str())),
            ("Weekly · all models", Some("soon")),
            ("Weekly · all models", None),
        ] {
            let held = hold(label, Some(90.0), resets_at, 97, true, now());
            assert_eq!(held, None, "{label} {resets_at:?}");
        }
    }
}
