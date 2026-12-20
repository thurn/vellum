//! Lists the distinct recording shapes and optionally replaces the test corpus.

use std::collections::{BTreeSet, HashSet};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use app_client::driver::Mode;
use serde_json::json;

use super::options::{Options, Usage};
use super::{Printed, test};
use crate::faults::Listed;
use crate::{corpus, pages, recordings, runner};

pub(super) const SNAPSHOT: &str = "--snapshot";
pub(super) const AGAINST: &str = "--against";
/// With [`AGAINST`], reports only the signatures missing from the baseline and skips the
/// interface replay, so the landing gate can check a crate's recordings cheaply.
pub(super) const SIGNATURES: &str = "--signatures";
/// With `--against`, the windows to test, as `1440x900,375x647`. Without it, every window of
/// the test matrix.
pub(super) const WINDOWS: &str = "--windows";
/// A file of card slugs, one a line, whose recordings the listing and `--update` leave out. `just
/// client corpus` passes the cards whose files are drafts nobody has read, so the corpus never
/// names one.
pub(super) const WITHOUT: &str = "--without";

pub(super) fn corpus(options: &Options) -> Result<Printed, Usage> {
    if let Some(path) = options.value(SNAPSHOT) {
        if !options.rest.is_empty() {
            return Err(Usage("corpus --snapshot takes no prefix".to_owned()));
        }
        return snapshot(Path::new(path)).map_err(Usage);
    }
    if let Some(path) = options.value(AGAINST) {
        if !options.rest.is_empty() {
            return Err(Usage("corpus --against takes no prefix".to_owned()));
        }
        return sweep(
            Path::new(path),
            options.switch(SIGNATURES),
            options.value(WINDOWS),
        )
        .map_err(Usage);
    }
    let without = match options.value(WITHOUT) {
        Some(path) => left_out(Path::new(path)).map_err(Usage)?,
        None => BTreeSet::new(),
    };
    let groups = corpus::representatives_for(&options.rest, &without).map_err(Usage)?;
    let recordings: usize = groups.iter().map(|group| group.count).sum();
    let mut out = String::new();
    for group in &groups {
        let _ = writeln!(out, "{}\t{}", group.name, group.count);
    }
    let _ = writeln!(
        out,
        "{} signatures across {recordings} recording names",
        groups.len()
    );
    if options.switch(test::UPDATE) {
        let names = corpus::update_for(&options.rest, &groups, &without).map_err(Usage)?;
        let _ = writeln!(out, "Wrote {names} names to data/client/corpus.txt");
    }
    Ok(Printed::text(out))
}

/// The card slugs a `--without` file names.
fn left_out(path: &Path) -> Result<BTreeSet<String>, String> {
    let text = fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect())
}

/// The windows of the test matrix that `wanted` (`1440x900,375x647`) names, or all of them.
fn windows(wanted: Option<&str>) -> Result<Vec<kit_base::geometry::Window>, String> {
    let all = pages::Windows::All.windows();
    let Some(wanted) = wanted else {
        return Ok(all);
    };
    let mut out = Vec::new();
    for size in wanted.split(',') {
        let (width, height) = size
            .split_once('x')
            .and_then(|(w, h)| Some((w.parse::<f32>().ok()?, h.parse::<f32>().ok()?)))
            .ok_or_else(|| format!("{WINDOWS} takes sizes as 1440x900,375x647, not {size:?}"))?;
        let found: Vec<_> = all
            .iter()
            .filter(|window| {
                (window.size.width - width).abs() < 0.5 && (window.size.height - height).abs() < 0.5
            })
            .copied()
            .collect();
        if found.is_empty() {
            return Err(format!("no window of the test matrix is {size}"));
        }
        out.extend(found);
    }
    Ok(out)
}

/// Writes the corpus signature digests once for all the parts of a sweep.
fn snapshot(path: &Path) -> Result<Printed, String> {
    corpus::read()?;
    let shapes: HashSet<corpus::ShapeDigest> = corpus::shapes()?
        .into_iter()
        .map(|(_, shape)| shape.map(|s| corpus::shape_digest(&s)))
        .collect::<Result<_, _>>()?;
    let bytes = postcard::to_stdvec(&shapes).map_err(|error| error.to_string())?;
    let compressed = miniz_oxide::deflate::compress_to_vec(&bytes, 1);
    fs::write(path, compressed).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(Printed::text(String::new()))
}

fn sweep(path: &Path, signatures_only: bool, wanted: Option<&str>) -> Result<Printed, String> {
    let compressed = fs::read(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let bytes = miniz_oxide::inflate::decompress_to_vec(&compressed)
        .map_err(|error| format!("{}: {error}", path.display()))?;
    let baseline: HashSet<corpus::ShapeDigest> =
        postcard::from_bytes(&bytes).map_err(|error| format!("{}: {error}", path.display()))?;
    let mut missing = Vec::new();
    let mut faults = Vec::new();
    for (name, shape) in corpus::shapes()? {
        match shape {
            Ok(shape) if !baseline.contains(&corpus::shape_digest(&shape)) => missing.push(name),
            Ok(_) => {}
            Err(error) => faults.push(error),
        }
    }
    if signatures_only {
        let fault = !missing.is_empty() || !faults.is_empty();
        let text = format!(
            "{}\n",
            json!({ "missing": missing, "faults": faults, "tests": 0 })
        );
        return Ok(Printed { text, fault });
    }
    let windows = windows(wanted)?;
    let tests: Vec<_> = recordings::entries()?
        .iter()
        .flat_map(|entry| {
            windows.iter().map(|window| runner::Test {
                recording: entry.name.to_owned(),
                seat: super::options::side_of(entry.seat()),
                size: window.size,
                scale: window.scale,
                profile: None,
                locale: crate::locale::Locale::English,
                font_scale: app_client::settings::FontScale::Normal,
            })
        })
        .collect();
    let listed = Listed::read()?;
    for outcome in runner::run(&tests, Mode::EveryTick) {
        if let Some(ref error) = outcome.error {
            faults.push(format!("{}: {error}", outcome.test.name()));
        }
        let excess = listed.excess(&outcome);
        if let Some(first) = excess.first() {
            faults.push(format!(
                "{}: {} fault(s), first {} at {} ms: {}",
                outcome.test.name(),
                excess.len(),
                first.rule.word(),
                first.at / 1_000_000,
                first.message
            ));
        }
    }
    let fault = !missing.is_empty() || !faults.is_empty();
    let text = format!(
        "{}\n",
        json!({ "missing": missing, "faults": faults, "tests": tests.len() })
    );
    Ok(Printed { text, fault })
}
