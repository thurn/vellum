//! A defect only counts once, even when several checks catch it. A
//! replacement needs its own failure in that episode and independent
//! evidence that it could run before the first failure was observed.

use super::{CONFIG_FILE, Clock, Config, Exit, Kind, Path, Reply, SystemClock, read_manifest};
use ignite_core::manifest::{Manifest, NativeTier, Stage};
use ignite_store::hub::replay::{self, Control, Observation, Projection};
use serde::Serialize;
use serde_json::json;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
};

pub(super) fn run(dir: &Path, days: u32, path: Option<&Path>, pair: Option<(&str, &str)>) -> Reply {
    if !(1..=31).contains(&days)
        || pair.is_some_and(|(a, b)| a == b || a.is_empty() || b.is_empty())
    {
        return Reply::text(
            Exit::Usage,
            "Use 1 to 31 days and two different check names for a replacement.",
        );
    }
    match proposed(dir) {
        Err(e) => Reply::text(Exit::Usage, e),
        Ok((config, manifest)) => match evidence(dir, days, path) {
            Err(e) => e,
            Ok(report) => evaluate(&report, &config, &manifest, pair),
        },
    }
}

fn proposed(dir: &Path) -> Result<(Config, Manifest), String> {
    let root = ignite_git::tracked::toplevel(dir).map_err(|e| e.to_string())?;
    let text = std::fs::read_to_string(root.join(CONFIG_FILE)).map_err(|e| e.to_string())?;
    let config = Config::parse(CONFIG_FILE, &text).map_err(|e| e.to_string())?;
    let manifest = read_manifest(&root.join(&config.repository.checks))?;
    let errors = manifest.share_errors(&config);
    if !errors.is_empty() {
        return Err(errors.join("\n"));
    }
    Ok((config, manifest))
}

fn evidence(dir: &Path, days: u32, path: Option<&Path>) -> Result<Projection, Reply> {
    if let Some(path) = path {
        let now = SystemClock.now();
        let since = now.plus_seconds(-f64::from(days) * 86_400.);
        return ignite_store::hub::open_read_only(path)
            .and_then(|conn| replay::project(&conn, since, now))
            .map_err(|e| {
                Reply::text(
                    Exit::Usage,
                    format!("{} failed to open or query. {e}", path.display()),
                )
            });
    }
    let env = |name: &str| std::env::var(name).ok();
    let actor =
        crate::client::session_from_env(env).map_or_else(|| "ignite".to_owned(), |s| s.to_string());
    let value = crate::ticket::Hub::load(dir, actor, env)
        .and_then(|hub| {
            hub.get(&["checks", "replay"], &[("days", days.to_string())])?
                .json()
        })
        .map_err(crate::ticket::http::Failure::into_reply)?;
    serde_json::from_value(value).map_err(|e| Reply::text(Exit::Unreachable, e.to_string()))
}

#[derive(Default, Serialize)]
struct Rate {
    caught: usize,
    total: usize,
}

impl Rate {
    fn add(&mut self, eligible: bool, caught: bool) {
        self.total += usize::from(eligible);
        self.caught += usize::from(eligible && caught);
    }
    fn below(&self, percent: usize) -> bool {
        100 * self.caught < percent * self.total
    }
    fn display(&self) -> String {
        if self.total == 0 {
            "unmeasured".into()
        } else {
            format!("{}/{}", self.caught, self.total)
        }
    }
}

/// The fewest episodes that must count toward the before-promotion rate for
/// the floor to pass. A rate over a handful of incidents says little: with
/// fewer than this, one lucky or unlucky episode would decide the verdict, and
/// the hub's result cache is pruned within about a week, so a thin sample is
/// the normal case rather than proof that the checks work.
const MIN_MEASURED: usize = 5;

#[derive(Default, Serialize)]
struct Results {
    protected_or_severe: Rate,
    pre_staging: Rate,
    pre_promotion: Rate,
    replacement: Rate,
    lost: BTreeSet<String>,
    unproven: BTreeSet<String>,
    /// Episodes with no row that has complete evidence. They count toward no rate.
    unmeasured: usize,
    unclassified_severity: usize,
    truncated: bool,
}

/// The proposed stage is the declaration under review, even before its
/// switch is enabled. A stage with no prior automatic runs is unproven.
fn selected(
    row: &Observation,
    config: &Config,
    manifest: &Manifest,
) -> Result<(bool, bool), &'static str> {
    row.failed.ok_or(
        "no exact failure before repair (result history is normally pruned within a week)",
    )?;
    let prior = row.prior.ok_or("no prior run before the first failure")?;
    let family = row
        .check
        .split_once(':')
        .map_or(row.check.as_str(), |(f, _)| f);
    let Some(declared) = manifest.families.get(family) else {
        return Ok((false, false));
    };
    if manifest.covered_by.contains_key(family) {
        return Ok((false, false));
    }
    let f = &declared.family;
    if f.kind == Kind::Exploration
        || f.native_tier == NativeTier::Scheduled
        || matches!(f.stage, Stage::Author | Stage::Nightly | Stage::AfterMaster)
    {
        return Ok((false, false));
    }
    if !prior.gate && !prior.candidate {
        return Err("no earlier gate or candidate execution");
    }
    // Conditional file triggers cannot be assumed to have fired when
    // the historical change paths are unavailable.
    let unconditional =
        f.zero_extra_builds_always_when.is_none() && f.always && f.always_when.is_empty();
    let mandatory = unconditional || f.builds;
    let fits = if let Some(share) = f.cpu_minutes {
        mandatory || prior.through_seconds.ok_or("no prior CPU estimate")? <= share.seconds() + 1e-9
    } else {
        true
    };
    let gate = prior.gate && (mandatory || f.stage == Stage::Gate && fits);
    let before = gate || fits || config.rules.is_protected(&row.check);
    Ok((gate, before))
}

pub(super) fn evaluate(
    projection: &Projection,
    config: &Config,
    manifest: &Manifest,
    pair: Option<(&str, &str)>,
) -> Reply {
    let mut groups = BTreeMap::<&str, Vec<&Observation>>::new();
    for row in &projection.rows {
        groups.entry(&row.episode).or_default().push(row);
    }
    let mut results = Results {
        truncated: projection.truncated,
        ..Results::default()
    };
    for (episode, rows) in groups {
        if let Some((slow, fast)) = pair {
            if !rows.iter().any(|r| r.check == slow) {
                continue;
            }
            let (mut covered, mut complete) = (false, false);
            for row in rows.iter().filter(|r| r.check == slow || r.check == fast) {
                match selected(row, config, manifest) {
                    Ok((_, before)) => {
                        // The replaced check's own failure is the defect being scored.
                        complete |= row.check == slow;
                        covered |= row.check == fast && before;
                    }
                    Err(reason) => {
                        results
                            .unproven
                            .insert(format!("{episode} {} {reason}", row.check));
                    }
                }
            }
            if !complete {
                results.unmeasured += 1;
                continue;
            }
            results.replacement.add(true, covered);
            if !covered {
                results.lost.insert(episode.into());
            }
            continue;
        }
        let (mut gate, mut before, mut protected) = (false, false, false);
        let (mut early, mut caught, mut complete) = (false, false, false);
        for row in rows {
            protected |= row.severe || config.rules.is_protected(&row.check);
            match row.control {
                Some(Control::Gate) => {
                    gate = true;
                    before = true;
                }
                Some(Control::Candidate) => before = true,
                Some(Control::Nightly) => (),
                None => {
                    results
                        .unproven
                        .insert(format!("{episode} {} unknown control stage", row.check));
                }
            }
            match selected(row, config, manifest) {
                Ok((at_gate, at_tip)) => {
                    complete = true;
                    early |= at_gate;
                    caught |= at_tip;
                }
                Err(reason) => {
                    results
                        .unproven
                        .insert(format!("{episode} {} {reason}", row.check));
                }
            }
        }
        if !complete {
            results.unmeasured += 1;
            continue;
        }
        results.unclassified_severity += usize::from(!protected);
        results.protected_or_severe.add(protected, caught);
        results.pre_staging.add(gate, early);
        results.pre_promotion.add(before, caught);
        if (gate && !early) || ((protected || before) && !caught) {
            results.lost.insert(episode.into());
        }
    }
    results.reply(pair)
}

impl Results {
    fn reply(&self, pair: Option<(&str, &str)>) -> Reply {
        let mut text = String::new();
        let measured = if let Some((slow, fast)) = pair {
            let _ = writeln!(
                text,
                "{fast} retained {} confirmed defects detected by {slow}.",
                self.replacement.display()
            );
            self.replacement.total > 0
        } else {
            for (label, rate) in [
                (
                    "Protected or severe before promotion",
                    &self.protected_or_severe,
                ),
                ("Before staging", &self.pre_staging),
                ("Before promotion", &self.pre_promotion),
            ] {
                let _ = writeln!(text, "{label}  {}", rate.display());
            }
            let _ = writeln!(
                text,
                "{} defects had no severe label or protection.",
                self.unclassified_severity
            );
            self.pre_promotion.total + self.protected_or_severe.total > 0
        };
        let _ = writeln!(
            text,
            "The rates cover only incidents with complete evidence. {} incidents had none and are not counted.",
            self.unmeasured
        );
        let enough = pair.is_some() || self.pre_promotion.total >= MIN_MEASURED;
        if measured && !enough {
            let _ = writeln!(
                text,
                "The floor fails: not enough measured incidents, {} of the {MIN_MEASURED} required.",
                self.pre_promotion.total
            );
        }
        if !measured {
            text.push_str("No usable control sample.\n");
        }
        if self.truncated {
            text.push_str("The bounded history is incomplete. Try a shorter interval.\n");
        }
        for id in &self.lost {
            let _ = writeln!(text, "Missed {id}");
        }
        for detail in &self.unproven {
            let _ = writeln!(text, "Unproven {detail}");
        }
        let pass = measured
            && enough
            && !self.truncated
            && !self.protected_or_severe.below(100)
            && !self.pre_staging.below(95)
            && !self.pre_promotion.below(100)
            && !self.replacement.below(100);
        let mut reply = Reply::text(
            if pass {
                Exit::Success
            } else {
                Exit::CheckFailed
            },
            text,
        );
        reply.json = Some(
            json!({"passed":pass,"measured":measured,"unmeasured":self.unmeasured,"results":self}),
        );
        reply
    }
}
