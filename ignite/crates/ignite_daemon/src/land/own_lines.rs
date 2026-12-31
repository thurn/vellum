//! Finds a compiler or lint diagnostic that points at a line the change wrote.
//!
//! A landing whose build or lint fails builds the same check on `staging`, to learn whether
//! `staging` fails it too. A line the change wrote is not there, so no result of that build
//! could excuse a diagnostic on it: the landing is refused without the build. In the 24 hours
//! to 8:35 PM Pacific on December 30, 2026, landings made 160 such builds of `staging` for
//! Clippy alone, with 3.2 CPU hours.

use std::collections::BTreeSet;

use ignite_core::ids::CheckName;

use super::Landing;
use super::base::Pass;
use crate::checks::CheckRun;
use crate::server::Context;

/// A place that a diagnostic points at, with the source line it shows there.
struct Place<'a> {
    path: &'a str,
    line: usize,
    source: &'a str,
}

/// The primary place of each error and warning in `text`, as rustc renders them. The places
/// of notes and help are left out.
fn places(text: &str) -> Vec<Place<'_>> {
    let mut found = Vec::new();
    let mut lines = text.lines();
    while let Some(header) = lines.next() {
        if !header.starts_with("error") && !header.starts_with("warning") {
            continue;
        }
        let Some(at) = lines
            .next()
            .and_then(|l| l.trim_start().strip_prefix("--> "))
        else {
            continue;
        };
        let mut parts = at.trim_end().rsplitn(3, ':');
        let (Some(_column), Some(line), Some(path)) = (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        let Ok(line) = line.parse::<usize>() else {
            continue;
        };
        for shown in lines.by_ref() {
            if shown.trim().is_empty() {
                break;
            }
            if let Some((number, source)) = shown.split_once('|')
                && number.trim().parse() == Ok(line)
            {
                // A span over several lines has a mark between the gutter and the code.
                let source = source.trim();
                let source = source.strip_prefix("/ ").unwrap_or(source).trim();
                found.push(Place { path, line, source });
                break;
            }
        }
    }
    found
}

/// Whether `path`, as a compiler prints it, names the repository's file `file`. A compiler
/// prints a path from its workspace, or an absolute one.
fn names(path: &str, file: &str) -> bool {
    let ends = |long: &str, short: &str| {
        long.strip_suffix(short)
            .is_some_and(|rest| rest.is_empty() || rest.ends_with('/'))
    };
    ends(file, path) || ends(path, file)
}

/// The first of `checks` whose failure in `run` has a diagnostic on a line the change wrote,
/// with that `file:line`. A line counts when the change's file holds it there and the file at
/// the base holds no line like it. `None` when unsure, which leaves the landing to compare.
pub(super) fn written_by_change(
    ctx: &Context,
    pass: &Pass<'_>,
    checks: &[CheckName],
    run: &CheckRun,
) -> Option<(CheckName, String)> {
    let (onto, head) = (&pass.rebased.onto, &pass.rebased.head);
    let changed = ctx.git.changed(onto, head).ok()?;
    for check in checks {
        let failure = run.failures.iter().find(|f| f.check == *check)?;
        let mut logs: BTreeSet<std::path::PathBuf> =
            failure.output.iter().map(Into::into).collect();
        if failure.reason.is_some() {
            logs.extend(run.build_failures.iter().map(|(_, log)| log.clone()));
        }
        let mut texts: Vec<String> = logs
            .iter()
            .filter_map(|log| std::fs::read(log).ok())
            .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
            .collect();
        texts.extend(failure.message.clone());
        for place in texts.iter().flat_map(|text| places(text)) {
            for file in changed.iter().filter(|file| names(place.path, file)) {
                let Ok(Some(text)) = ctx.git.read_file(head, file) else {
                    continue;
                };
                let shown = text.lines().nth(place.line.wrapping_sub(1));
                if shown.map(str::trim) != Some(place.source) {
                    continue;
                }
                let at_base = ctx.git.read_file(onto, file).ok()?;
                if at_base.is_some_and(|b| b.lines().any(|l| l.trim() == place.source)) {
                    continue;
                }
                return Some((check.clone(), format!("{file}:{}", place.line)));
            }
        }
    }
    None
}

impl Landing {
    /// Why the landing is refused without building `staging`, when a check of a build family
    /// among `failed` has a diagnostic on a line the change wrote. Other families' output is
    /// not read, because a test may print diagnostics of its own.
    pub(super) fn fails_on_own_lines(
        &self,
        ctx: &Context,
        pass: &Pass<'_>,
        failed: &[CheckName],
        run: &CheckRun,
    ) -> Option<String> {
        let builds = self.gate.build_families();
        let built: Vec<CheckName> = failed
            .iter()
            .filter(|check| builds.contains_key(check.family()))
            .cloned()
            .collect();
        let (check, at) = written_by_change(ctx, pass, &built, run)?;
        Some(why(&check, &at))
    }
}

/// Why a landing with such a diagnostic is refused without building `staging`.
pub(super) fn why(check: &CheckName, at: &str) -> String {
    format!(
        "{check} points at {at}, a line this change wrote, so staging was not built to compare \
         the failures"
    )
}
