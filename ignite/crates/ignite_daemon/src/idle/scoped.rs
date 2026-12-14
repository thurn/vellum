//! A manual Linux rebuild at a local revision. Software counts are not hardware
//! samples. Neither the ordinary rebuild history nor its schedule is changed.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::time::Duration;

use ignite_core::config::Os;
use ignite_core::ids::{Commit, TreeId};
use ignite_core::protocol::client::{Exit, Reply};
use ignite_core::protocol::hub::CompileUnit;
use ignite_core::traits::{Error, Result};

use super::Idle;
use crate::server::Context;
use crate::steps;

const USAGE: &str =
    "usage: ignite rebuild <name> --count-crates <crate1,crate2> --at <local-commit>";

fn parse<'a>(args: &[&'a str]) -> Result<(&'a str, Vec<String>, &'a str)> {
    let usage = || Error::Invalid(USAGE.into());
    let (mut name, mut crates, mut at) = (None, None, None);
    let mut args = args.iter().copied();
    while let Some(arg) = args.next() {
        if !arg.starts_with("--") && name.is_none() {
            name = Some(arg);
            continue;
        }
        let (flag, inline) = arg
            .split_once('=')
            .map_or((arg, None), |(k, v)| (k, Some(v)));
        let value = inline
            .or_else(|| args.next())
            .filter(|v| !v.is_empty() && !v.starts_with("--"))
            .ok_or_else(usage)?;
        match flag {
            "--at" if at.is_none() => at = Some(value),
            "--count-crates" if crates.is_none() => crates = Some(value),
            _ => return Err(usage()),
        }
    }
    let mut requested = Vec::new();
    for name in crates.ok_or_else(usage)?.split(',') {
        if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            return Err(Error::Invalid(format!(
                "expected a rustc crate name, got {name:?}"
            )));
        }
        if !requested.iter().any(|n| n == name) {
            requested.push(name.to_owned());
        }
    }
    Ok((name.ok_or_else(usage)?, requested, at.ok_or_else(usage)?))
}

pub(super) fn run(idle: &Idle, ctx: &Context, flags: &[&str]) -> Result<Reply> {
    let (name, crates, sha) = parse(flags)?;
    if idle.settings.os != Os::Linux {
        return Err(Error::Invalid(
            "--count-crates requires Linux with Cachegrind".into(),
        ));
    }
    let edit = ctx
        .config
        .rebuild
        .iter()
        .find(|edit| edit.name == name)
        .ok_or_else(|| Error::NotFound(format!("no rebuild edit is named {name}")))?;
    let commit = idle.host.counting_commit(sha)?;
    let _work = idle.work()?;
    idle.undo_unfinished(ctx)?;
    let (tree, path) = wait_for_tree(idle, &commit)?;
    steps::step(format!("measuring {name}"));
    let measured = idle.measure(ctx, edit, &tree, &path, Some(&crates));
    let released = idle.host.release(&tree, None);
    let products = measured?;
    released?;
    let mut text = format!("{name} at {commit}  Cachegrind instruction references (Ir)\n");
    let mut counts = BTreeMap::new();
    if products.is_empty() {
        return Err(Error::Io("no product was measured".into()));
    }
    for (product, units) in &products {
        let measured = totals(&crates, units)
            .map_err(|e| Error::Io(format!("{product} could not be measured. {e}")))?;
        let matched: Vec<_> = compilations(units)
            .filter(|u| measured.contains_key(&u.crate_name))
            .collect();
        let sum = measured.values().copied().try_fold(0, add)?;
        let _ = writeln!(
            text,
            "product {product}  {sum} Ir  {} matched units",
            matched.len()
        );
        for unit in matched {
            let _ = writeln!(
                text,
                "  unit {}  {:.0} Ir",
                unit.crate_name,
                unit.instructions.unwrap_or_default()
            );
        }
        for (name, value) in measured {
            let accumulated = counts.entry(name).or_insert(0);
            *accumulated = add(*accumulated, value)?;
        }
    }
    let mut total = 0_u64;
    for (name, count) in counts {
        let _ = writeln!(text, "  {name}  {count}");
        total = add(total, count)?;
    }
    let _ = writeln!(text, "total  {total}");
    Ok(Reply::text(Exit::Success, text))
}

/// How often a scoped rebuild asks for a landing tree again while every one is busy.
const TREE_POLL: Duration = if cfg!(test) {
    Duration::from_millis(1)
} else {
    Duration::from_secs(15)
};

/// How many polls make one minute at the 15 seconds that [`TREE_POLL`] is outside tests.
const POLLS_PER_MINUTE: u32 = 60 / 15;

/// How long it waits for one before it gives up.
const TREE_WAIT_MINUTES: u32 = 60;

/// How many times it asks before it gives up: [`TREE_WAIT_MINUTES`] at the 15 seconds that
/// [`TREE_POLL`] is outside tests.
const TREE_POLLS: u32 = TREE_WAIT_MINUTES * POLLS_PER_MINUTE;

/// Leases a landing tree at `commit`, waiting while every one is busy.
///
/// The measurement gave up at once when no tree was free. With two landing trees, one kept for
/// landings and the other held by tip rounds for most of each half hour, two workers in a row
/// on 2026-12-13 got "no landing tree is free" from every attempt and released their ticket.
///
/// `ignite rebuild` runs as a non-resumable verb process, so the daemon's stall watchdog ends it
/// after 20 minutes without a changing step, log output, or daemon-managed command. Updating the
/// step text each minute lets the mirror send `host-step` so the watchdog sees that the 60-minute
/// wait is still alive.
fn wait_for_tree(idle: &Idle, commit: &Commit) -> Result<(TreeId, PathBuf)> {
    let activity = steps::current();
    let mut waiting = None;
    let mut reported_minute = None;
    for poll in 0..=TREE_POLLS {
        if let Some(tree) = idle.host.lease(commit)? {
            return Ok(tree);
        }
        if steps::stop_requested() {
            return Err(Error::Conflict(
                "stopped waiting for a landing tree".to_owned(),
            ));
        }
        waiting.get_or_insert_with(|| steps::waiting("a free landing tree"));
        let minute = poll / POLLS_PER_MINUTE;
        if reported_minute != Some(minute) {
            reported_minute = Some(minute);
            steps::step(format!(
                "waiting for a free landing tree ({minute}/{TREE_WAIT_MINUTES} min)"
            ));
        }
        match &activity {
            Some(activity) => {
                activity.wait_stop_requested(TREE_POLL);
            }
            None => std::thread::sleep(TREE_POLL),
        }
    }
    Err(Error::Conflict(format!(
        "no landing tree was free beside the one kept for landings for {TREE_WAIT_MINUTES} minutes; try again"
    )))
}

fn add(a: u64, b: u64) -> Result<u64> {
    a.checked_add(b)
        .ok_or_else(|| Error::Io("Cachegrind instruction count overflow".into()))
}

/// Nextest launches test binaries to list their cases even with --no-run.
/// Those rows share the compiler log and can have the same crate name. Only
/// the runner marks its rows this way. Every other selected row needs proof.
fn compilations(units: &[CompileUnit]) -> impl Iterator<Item = &CompileUnit> {
    units
        .iter()
        .filter(|unit| unit.mode != crate::wrap::RUN_MODE)
}

pub(super) fn totals(crates: &[String], units: &[CompileUnit]) -> Result<BTreeMap<String, u64>> {
    let mut counts: BTreeMap<_, _> = crates.iter().cloned().map(|name| (name, 0)).collect();
    for unit in compilations(units) {
        let Some(count) = counts.get_mut(&unit.crate_name) else {
            continue;
        };
        // A new client can outlive a rollback to a daemon that ignores the
        // optional counting field. Only accept explicitly tagged counts.
        let Some(n) = unit.instructions.filter(|n| {
            unit.mode == crate::wrap::COUNT_MODE
                && n.fract() == 0.0
                && *n > 0.0
                && *n <= (1_u64 << 53) as f64
        }) else {
            return Err(Error::Io(format!(
                "no exact Cachegrind count for {}",
                unit.crate_name
            )));
        };
        *count = add(*count, n as u64)?;
    }
    if let Some((name, _)) = counts.iter().find(|(_, n)| **n == 0) {
        return Err(Error::Io(format!(
            "{name} was not rebuilt or its Cachegrind count was lost"
        )));
    }
    Ok(counts)
}
