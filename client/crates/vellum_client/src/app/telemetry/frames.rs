//! Tier and rate changes and frame statistics for frames that no `game_finished` covered.

use kit_ui::input::Tier;
use vellum_telemetry::Event;

use super::Hooks;
use crate::field::Summary;

/// The word the frame log and the events use for `tier`.
pub(super) fn tier_word(tier: Tier) -> &'static str {
    match tier {
        Tier::Baseline => "baseline",
        Tier::Enhanced => "enhanced",
    }
}

pub(super) fn changed(from: &str, to: &str, reason: &str) -> Event {
    Event::TierChanged {
        from: from.to_owned(),
        to: to.to_owned(),
        reason: reason.to_owned(),
    }
}

/// Why a summary was sent.
#[derive(Clone, Copy)]
pub enum Reason {
    /// The player left a game before it ended.
    LeftMatch,
    /// The app closed cleanly.
    Closed,
    /// A phone's app went to the background.
    Backgrounded,
}

impl Reason {
    const fn name(self) -> &'static str {
        match self {
            Self::LeftMatch => "left_match",
            Self::Closed => "closed",
            Self::Backgrounded => "backgrounded",
        }
    }
}

/// Builds the `frames_summary` event for `summary`.
fn event(summary: &Summary, reason: Reason) -> Event {
    Event::FramesSummary {
        screen: summary.screen.to_owned(),
        frame_ms: summary.frame_ms.map(|p| [p.p50, p.p95, p.p99]),
        breakdown: summary.breakdown.clone(),
        late_frames: summary.late_frames,
        present_interval_ms: summary.present_gap_ms.map(|p| [p.p50, p.p95, p.p99, p.max]),
        peak_memory_mb: summary.peak_memory_bytes.map(super::matches::megabytes),
        seconds: summary.seconds,
        reason: reason.name().to_owned(),
    }
}

impl Hooks {
    /// Sends `frames_summary` for each of `summaries`.
    pub fn frames_summary(&self, summaries: impl IntoIterator<Item = Summary>, reason: Reason) {
        if let Some(telemetry) = &self.telemetry {
            for summary in summaries {
                telemetry.record(&event(&summary, reason));
            }
        }
    }
}
