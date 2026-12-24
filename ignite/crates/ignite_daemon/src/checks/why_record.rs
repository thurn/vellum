//! Check discovery and history for `ignite why`. A family can require a build just to list
//! its checks. Search the names we already have before asking for a fresh listing.

use std::collections::BTreeSet;

use ignite_core::ids::CheckName;
use ignite_core::manifest::Kind;
use ignite_core::protocol::builds::{Counts, Repairs};
use ignite_core::protocol::client::{Exit, Reply};
use ignite_core::protocol::hub::{CheckFix, CheckState, CheckStats};

use super::verbs::{matches, render};
use super::{Checks, OpenTree};
use crate::server::Context;

/// The lines that name a check, its family and its record.
pub(super) fn head_lines(
    checks: &Checks,
    check: &str,
    family_name: &str,
    stats: Option<&CheckStats>,
) -> Vec<(String, String)> {
    let mut lines = vec![("check".to_owned(), check.to_owned())];
    if let Some(declared) = checks.settings.manifest.families.get(family_name) {
        let family = &declared.family;
        let kind = match family.kind {
            Kind::Regression => "regression",
            Kind::Exploration => "exploration",
        };
        let platforms = if family.platforms.is_any() {
            "any platform".to_owned()
        } else {
            format!("on {}", checks.settings.os.as_str())
        };
        let always = if family.always { ", always set" } else { "" };
        lines.push((
            "family".to_owned(),
            format!("{family_name} ({kind}, {platforms}{always})"),
        ));
    }
    let record = match stats {
        Some(s) => {
            let runs: u32 = s.areas.iter().map(|a| a.runs).sum();
            let failures: u32 = s.areas.iter().map(|a| a.failures).sum();
            let cost = s.median_cost.map_or_else(String::new, |c| {
                let unit = if &*s.unit == "cpu_s" {
                    "CPU s"
                } else {
                    "billion"
                };
                format!("; median cost {c} {unit}")
            });
            format!("{failures} failures in {runs} runs{cost}")
        }
        None => "never run".to_owned(),
    };
    lines.push(("record".to_owned(), record));
    if let Some(s) = stats {
        let state_text = match s.state {
            CheckState::On => "on",
            CheckState::Off => "off: switched off as flaky",
            CheckState::Uncached => "uncached: an audit disagreed",
        };
        lines.push(("state".to_owned(), state_text.to_owned()));
    }
    history_lines(checks, check, family_name, &mut lines);
    lines
}

fn history_lines(checks: &Checks, check: &str, family: &str, lines: &mut Vec<(String, String)>) {
    match checks.history.fix_outcomes(check) {
        Ok(fixes) => lines.extend(fix_lines(fixes)),
        Err(_) => lines.push((
            "fix outcomes (30d)".to_owned(),
            "history unavailable".to_owned(),
        )),
    }
    build_lines(checks, family, lines);
}

fn build_lines(checks: &Checks, family: &str, lines: &mut Vec<(String, String)>) {
    let label = "build CPU (30d)".to_owned();
    match checks.history.build_report(family) {
        Err(_) => lines.push((label, "history unavailable".to_owned())),
        Ok(report) if report.products.is_empty() => {
            lines.push((label, "no family products recorded".to_owned()));
        }
        Ok(report) => {
            lines.push((
                label,
                format!("shared products {}", report.products.join(", ")),
            ));
            if report.reasons.is_empty() {
                lines.push(("builds".to_owned(), "none recorded".to_owned()));
            }
            for cost in report.reasons {
                let cpu = format!("{:.2} CPU s", cost.cpu_s);
                let detail = match cost.recent_operation_id {
                    Some(id) => format!("{cpu} (recent operation ID example {id})"),
                    None => cpu,
                };
                lines.push((cost.reason, detail));
            }
        }
    }
}

fn fix_lines(fixes: Vec<CheckFix>) -> Vec<(String, String)> {
    let mut repairs = Repairs::default();
    for fix in &fixes {
        repairs.add(fix.source.as_str(), fix.outcome.as_str(), 1);
    }
    let text = |c: Counts| {
        format!(
            "{} product catches, {} test-only repairs",
            c.product, c.test_only
        )
    };
    let mut lines = vec![
        ("gate (30d)".to_owned(), text(repairs.gate)),
        ("candidate (30d)".to_owned(), text(repairs.candidate)),
    ];
    if fixes.is_empty() {
        lines.push(("fix outcomes (30d)".to_owned(), "none recorded".to_owned()));
    }
    lines.extend(fixes.into_iter().map(|fix| {
        (
            "fix outcomes (30d)".to_owned(),
            format!(
                "{}  {}  {} ({})",
                fix.at.day(),
                fix.outcome.as_str(),
                fix.ticket,
                fix.source.as_str()
            ),
        )
    }));
    lines
}

/// A check can be removed as part of a fix, leaving only the outcome history.
fn removed_check(checks: &Checks, wanted: &str) -> Reply {
    if let Ok(check) = CheckName::new(wanted)
        && let Ok(fixes) = checks.history.fix_outcomes(check.as_str())
        && !fixes.is_empty()
    {
        let mut lines = vec![("check".to_owned(), wanted.to_owned())];
        lines.extend(fix_lines(fixes));
        if let Some((family, _)) = wanted.split_once(':') {
            build_lines(checks, family, &mut lines);
        }
        return Reply::text(Exit::Success, render(&lines));
    }
    no_match(wanted)
}

pub(super) fn no_match(wanted: &str) -> Reply {
    Reply::text(
        Exit::Usage,
        format!(
            "no known check matches {wanted}. Use `ignite why <family>:<check>` to search that family in a build tree."
        ),
    )
}

pub(super) fn ambiguous<'a>(
    wanted: &str,
    found: impl ExactSizeIterator<Item = &'a CheckName>,
) -> Reply {
    let count = found.len();
    let names: Vec<_> = found.take(5).map(CheckName::as_str).collect();
    Reply::text(
        Exit::Usage,
        format!(
            "{count} checks match {wanted}: {}. Use `ignite why <family>:<check>` with one full name.",
            names.join(", ")
        ),
    )
}

/// A family takes precedence over a product of the same name. An unrecognized prefix
/// can still be part of a substring, a glob or a Rust path such as `module::test`.
fn scope<'a>(checks: &Checks, wanted: &'a str) -> Result<Option<&'a str>, Reply> {
    let manifest = &checks.settings.manifest;
    let prefix = wanted.split_once(':').map_or(wanted, |(name, _)| name);
    if wanted.is_empty() || wanted.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(no_match(wanted));
    }
    if manifest.families.contains_key(prefix) {
        if checks.families().any(|(name, _)| name == prefix) {
            return Ok(Some(prefix));
        }
        return Err(Reply::text(
            Exit::Usage,
            format!(
                "this machine does not run the {prefix} family. Run `ignite why {prefix}:<check>` on a machine that does."
            ),
        ));
    }
    if manifest.products.contains_key(prefix) && !wanted.contains("::") {
        let families = checks
            .families()
            .filter(|(_, family)| {
                family
                    .needs
                    .iter()
                    .chain(family.list_needs.iter().flatten())
                    .any(|p| p == prefix)
            })
            .map(|(name, _)| name)
            .collect::<Vec<_>>();
        let hint = families.first().map_or_else(
            || "Use `ignite why <family>:<check>`.".to_owned(),
            |name| {
                format!(
                    "Used by {}. Try `ignite why {name}:<check>`.",
                    families.join(", ")
                )
            },
        );
        return Err(Reply::text(
            Exit::Usage,
            format!("{prefix} is a build product. {hint}"),
        ));
    }
    if crate::deploy::parse_handle(wanted).is_some()
        || wanted.split_once('-').is_some_and(|(verb, id)| {
            verb.len() == 1
                && verb.as_bytes()[0].is_ascii_uppercase()
                && !id.is_empty()
                && id.bytes().all(|c| c.is_ascii_digit())
        })
    {
        return Err(Reply::text(
            Exit::Usage,
            format!(
                "{wanted} is an operation handle. Use `ignite wait {wanted}` to see its result."
            ),
        ));
    }
    Ok(None)
}

/// Only a qualified query explicitly asks for a fresh listing. For a bare search,
/// prefer the tree's kept listing, then the latest local names, then the hub.
/// A stale name can suggest a family but never supplies the tree's inputs.
///
/// `Err` holds the reply to give instead of listing: guidance, an ambiguity, or a record
/// read from the hub ([`stored_record`]). `inputs` says the caller asked for `--inputs`,
/// which always needs the tree's current listing.
pub(super) fn discover<'a>(
    checks: &'a Checks,
    ctx: &Context,
    tree: &OpenTree,
    wanted: &'a str,
    inputs: bool,
) -> Result<Vec<&'a str>, Reply> {
    let scope = scope(checks, wanted)?;
    if let Some(name) = scope
        && wanted.contains(':')
    {
        if !inputs && let Some(record) = stored_record(checks, ctx, tree, name, wanted) {
            return Err(record);
        }
        return Ok(vec![name]);
    }
    let all: Vec<_> = checks
        .families()
        .filter(|(name, _)| scope.is_none_or(|s| s == *name))
        .collect();
    let kept = checks.kept_listings(ctx, tree, &all);
    let mut found = BTreeSet::new();
    let mut unknown = Vec::new();
    for &(name, _) in &all {
        let listing = kept
            .get(name)
            .map(|(_, listing)| listing.clone())
            .or_else(|| checks.latest_listing(name).map(Into::into));
        if let Some(listing) = listing {
            found.extend(
                listing
                    .checks
                    .iter()
                    .filter(|c| matches(wanted, c.check.as_str()))
                    .map(|c| c.check.clone()),
            );
        } else {
            unknown.push(name);
        }
    }
    // A check may have been removed locally or added since the newest listing.
    // Its record can still explain the query when no local names match.
    if found.is_empty() {
        unknown = all.iter().map(|(name, _)| *name).collect();
    }
    let records = super::sources::stats_of(checks.history.as_ref(), unknown.into_iter(), &[], None);
    for record in records.into_values() {
        found.extend(
            record
                .checks
                .into_iter()
                .map(|s| s.check)
                .filter(|c| matches(wanted, c.as_str())),
        );
    }
    if found.len() > 1 {
        return Err(ambiguous(wanted, found.iter()));
    }
    if let Some(check) = found.first() {
        return Ok(all
            .into_iter()
            .map(|(name, _)| name)
            .filter(|name| *name == check.family())
            .collect());
    }
    if let Some(name) = scope {
        return Ok(vec![name]);
    }
    // A substring such as `it:case` or a glob such as `un*:case` can identify
    // a family even before its first listing. A Rust path has no such prefix.
    if let Some((prefix, rest)) = wanted.split_once(':')
        && !rest.starts_with(':')
        && !prefix.is_empty()
    {
        let mut candidates = all.iter().map(|(name, _)| *name).filter(|name| {
            if prefix.contains(['*', '?']) {
                matches(prefix, name)
            } else {
                name.ends_with(prefix)
            }
        });
        match (candidates.next(), candidates.next()) {
            (Some(one), None) => return Ok(vec![one]),
            (None, _) => return Ok(Vec::new()),
            _ => {}
        }
    }
    // A new check can be absent from both inventories. Without a family,
    // try only listings that need no build.
    Ok(all
        .into_iter()
        .filter(|(name, family)| {
            !kept.contains_key(*name)
                && family
                    .list_needs
                    .as_ref()
                    .unwrap_or(&family.needs)
                    .is_empty()
        })
        .map(|(name, _)| name)
        .collect())
}

/// `ignite why <check>` from outside any build tree: the record of the one check the hub knows
/// that matches `wanted`, found among the checks of the family its name starts with, or of
/// every family. `--inputs`, the cache and the gate's choice need a tree.
pub(super) fn outside_a_tree(checks: &Checks, wanted: &str, inputs: bool) -> Reply {
    if inputs {
        return Reply::text(
            Exit::Usage,
            "ignite why --inputs reads a tree's inputs: run it in a build tree",
        );
    }
    let families = match scope(checks, wanted) {
        Ok(Some(name)) => vec![name],
        Ok(None) => checks.families().map(|(name, _)| name).collect(),
        Err(reply) => return reply,
    };
    hub_record(checks, wanted, &families)
}

pub(super) fn hub_record(checks: &Checks, wanted: &str, families: &[&str]) -> Reply {
    let mut found: Vec<(String, CheckStats)> = Vec::new();
    for &family in families {
        let Ok(reply) = checks.history.stats(family) else {
            continue;
        };
        for stats in reply.checks {
            if matches(wanted, stats.check.as_str()) {
                found.push((family.to_owned(), stats));
            }
        }
    }
    let exact = found.iter().position(|(_, s)| s.check.as_str() == wanted);
    let (family, stats) = match (exact, found.len()) {
        (Some(index), _) => found.swap_remove(index),
        (None, 1) => found.remove(0),
        (None, 0) => return removed_check(checks, wanted),
        (None, _) => return ambiguous(wanted, found.iter().map(|(_, s)| &s.check)),
    };
    let mut lines = head_lines(checks, stats.check.as_str(), &family, Some(&stats));
    lines.push((
        "runs".to_owned(),
        "depends on the change: run ignite why in a build tree to see the gate's choice".to_owned(),
    ));
    Reply::text(Exit::Success, render(&lines))
}

/// The hub's record of an exact `<family>:<check>` name, when the family has no listing kept
/// for the tree's inputs and listing it needs build products. A worker's `ignite why` for one
/// check waited 45 minutes at "listing family ..." behind the builds and the work a relisting
/// needs, although it wanted only the check's record, which the hub already holds under that
/// name. Without a kept listing there is no input hash, so the reply
/// gives no cache verdict or gate choice, and says that `--inputs` lists the family at the
/// tree's inputs. A name the hub does not know, a glob, and a family that lists without
/// building are listed as before.
fn stored_record(
    checks: &Checks,
    ctx: &Context,
    tree: &OpenTree,
    family: &str,
    wanted: &str,
) -> Option<Reply> {
    if wanted.contains(['*', '?']) {
        return None;
    }
    let (name, declared) = checks.families().find(|(name, _)| *name == family)?;
    let needs = declared.list_needs.as_ref().unwrap_or(&declared.needs);
    if needs.is_empty()
        || !checks
            .kept_listings(ctx, tree, &[(name, declared)])
            .is_empty()
    {
        return None;
    }
    let stats = checks.history.stats(family).ok()?.checks;
    let stats = stats.into_iter().find(|s| s.check.as_str() == wanted)?;
    let mut lines = head_lines(checks, wanted, family, Some(&stats));
    lines.push((
        "runs".to_owned(),
        format!(
            "unknown: no listing of {family} is kept for this tree's inputs, so neither the cache nor the gate has a verdict. `ignite why {wanted} --inputs` lists it at the tree's inputs"
        ),
    ));
    Some(Reply::text(Exit::Success, render(&lines)))
}
