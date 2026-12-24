//! The fixed sample of the corpus that `client test --frame-limits` replays.

use std::collections::BTreeSet;

use serde_json::Value;

use app_client::driver::Mode;
use app_client::settings::FontScale;
use serde_json::json;

use super::Printed;
use super::options::{Options, Usage};
use super::selected::selected_tests;
use super::test::{ALL, FRAME_LIMITS, LIST, UPDATE, list_tests, stop, switches};
use crate::locale::Locale;
use crate::pages::Windows;
use crate::runner::{self, Frames, Limits, Outcome};

/// The recordings a `--frame-limits` run without `--all` replays, from
/// `data/client/frame-limit-sample.json`: every recording that came within a tenth of the limit
/// on the last full run, and the recordings whose name hashes into the stride.
pub(super) struct Sample {
    stride: u64,
    near_limit: BTreeSet<String>,
}

impl Sample {
    pub(super) fn read() -> Result<Self, String> {
        let path = crate::recordings::root().join("data/client/frame-limit-sample.json");
        let text = std::fs::read_to_string(&path)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        let json: Value =
            serde_json::from_str(&text).map_err(|error| format!("{}: {error}", path.display()))?;
        let stride = json["stride"]
            .as_u64()
            .filter(|stride| *stride > 0)
            .ok_or_else(|| format!("{}: `stride` is not a positive count", path.display()))?;
        let near_limit = json["near_limit"]
            .as_array()
            .ok_or_else(|| format!("{}: `near_limit` is not a list", path.display()))?
            .iter()
            .filter_map(|name| name.as_str().map(str::to_owned))
            .collect();
        Ok(Self { stride, near_limit })
    }

    pub(super) fn includes(&self, recording: &str) -> bool {
        // FNV-1a, so the sample does not change with the Rust version or the machine.
        let hash = recording
            .bytes()
            .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
                (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
            });
        self.near_limit.contains(recording) || hash % self.stride == 0
    }
}

/// The recordings with a test over nine tenths of the most-frames limit, sorted.
pub(super) fn near_limit(outcomes: &[Outcome], limits: &Limits) -> Vec<String> {
    let bar = limits.most_audit_frames / 10 * 9;
    let names: BTreeSet<String> = outcomes
        .iter()
        .filter(|outcome| outcome.error.is_none() && outcome.audit_frames() >= bar)
        .map(|outcome| outcome.test.recording.clone())
        .collect();
    names.into_iter().collect()
}

pub(super) fn frame_limits(options: &Options, prefix: &str) -> Result<Printed, Usage> {
    let (mode, windows) = switches(options)?;
    if !prefix.is_empty()
        || windows != Windows::All
        || stop(options)?.is_some()
        || mode != Mode::AtCheckTimes
        || options.locale != Locale::English
        || options.font_scale != FontScale::Normal
        || options.switch(UPDATE)
    {
        return Err(Usage(format!(
            "{FRAME_LIMITS} needs the default test matrix"
        )));
    }
    let every_test = options.switch(ALL);
    let mut tests = selected_tests(prefix, windows, false, Locale::English, FontScale::Normal)?;
    let sample = if every_test {
        None
    } else {
        let sample = Sample::read().map_err(Usage)?;
        tests.retain(|test| sample.includes(&test.recording));
        Some(sample)
    };
    if options.switch(LIST) {
        return Ok(list_tests(&tests));
    }
    let limits = Limits::read().map_err(Usage)?;
    let outcomes = runner::frame_counts(&tests);
    if let Some(failed) = outcomes.iter().find(|outcome| outcome.error.is_some()) {
        return Err(Usage(format!(
            "{}: {}",
            failed.test.name(),
            failed.error.as_deref().unwrap_or_default()
        )));
    }
    let over = limits.over(&outcomes, every_test);
    let fault = !over.is_empty();
    // A full run names the recordings that came within a tenth of the limit, which is what
    // `data/client/frame-limit-sample.json` lists as `near_limit` for the sampled runs.
    let near_limit = if every_test {
        near_limit(&outcomes, &limits)
    } else {
        Vec::new()
    };
    let tests = outcomes.len();
    let fixture_audit_median = runner::fixture_audit_median(&outcomes).unwrap_or(0);
    let most_audit_frames = outcomes
        .iter()
        .map(Outcome::audit_frames)
        .max()
        .unwrap_or(0);
    let text = if options.json {
        json!({
            "tests": tests,
            "over_limits": over,
            "fixture_median_frames": runner::fixture_median(&outcomes),
            "most_frames": Frames::of(&outcomes).map(|frames| frames.most),
            "fixture_median_audit_frames": fixture_audit_median,
            "most_audit_frames": most_audit_frames,
            "sampled": sample.is_some(),
            "near_limit": near_limit,
        })
        .to_string()
    } else if fault {
        over.join("\n")
    } else {
        format!(
            "{tests} tests within frame limits (fixture median {fixture_audit_median}, \
             maximum {most_audit_frames} audit frames)"
        )
    };
    Ok(Printed { text, fault })
}
