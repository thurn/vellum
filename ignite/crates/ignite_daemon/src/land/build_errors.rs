//! Tells the compiler errors of a change from those that `staging` has already.
//!
//! A build that fails on a change says nothing about whose fault it is. While `staging` itself
//! does not compile, every landing that builds the same package fails, and refusing them all
//! would stop the pool. So a failed build is left out only when it fails on the landing's
//! `staging` commit as well, with every compiler error that it has with the change. A build with
//! an error of its own refuses the landing, and so does one whose errors are unknown on either
//! side, such as one that the machine ended.

use std::collections::BTreeSet;
use std::path::Path;

use ignite_core::ids::CheckName;
use ignite_core::protocol::Outcome;

use super::base::Pass;
use super::comparison::Question;
use super::env::CheckVerdict;
use super::evidence::{self, Passes};
use super::{Landing, broken_build, own_lines, short};
use crate::checks::{CheckRun, Excused, Failure, GateRun};
use crate::server::Context;
use crate::steps;

/// How many of its own errors a refusal names.
const NAMED: usize = 3;

/// How many times one gate may leave builds out. A gate without them may choose others.
const ROUNDS: u32 = 3;

/// The compiler errors of the builds that failed in `run`, and of `failure`, a check that could
/// not be built. `root` is the tree they ran in. Empty when they are not known.
pub(super) fn of_run(run: &CheckRun, failure: Option<&Failure>, root: &Path) -> BTreeSet<String> {
    let logs = run.build_failures.iter().map(|(_, log)| log.clone());
    let own = failure.and_then(|f| f.output.as_ref()).map(Into::into);
    let logs: BTreeSet<std::path::PathBuf> = logs.chain(own).collect();
    let mut texts: Vec<String> = logs
        .iter()
        .filter_map(|log| std::fs::read(log).ok())
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .collect();
    texts.extend(failure.and_then(|f| f.message.clone()));
    let mut all = BTreeSet::new();
    for text in texts {
        let Some(errors) = compiler_errors(&text, root) else {
            return BTreeSet::new();
        };
        all.extend(errors);
    }
    all
}

/// Each error that rustc or Cargo reports in `text`: its message, its file and the source lines
/// it shows. Line numbers are left out, because an edit above an error moves it. `None` when a
/// compiler ended without saying why, so that errors may be missing.
fn compiler_errors(text: &str, root: &Path) -> Option<BTreeSet<String>> {
    let root = format!("{}/", root.display());
    let mut errors = BTreeSet::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        if !line.starts_with("error[") && !line.starts_with("error:") {
            continue;
        }
        // Cargo's count of the errors above, which has no count when the compiler was killed.
        if line.starts_with("error: could not compile") {
            if line.contains(" due to ") {
                continue;
            }
            return None;
        }
        if line.starts_with("error: aborting due to") {
            continue;
        }
        let mut error = line.replace(&root, "");
        for detail in lines.by_ref().map(str::trim) {
            if detail.is_empty() || detail.starts_with("help:") || detail.starts_with("note:") {
                break;
            }
            if let Some(place) = detail.strip_prefix("--> ") {
                let file = place.rsplitn(3, ':').last().unwrap_or(place);
                error.push('\n');
                error.push_str(&file.replace(&root, ""));
            } else if let Some((number, source)) = detail.split_once('|')
                && !number.trim().is_empty()
                && number.trim().chars().all(|c| c.is_ascii_digit())
            {
                error.push('\n');
                error.push_str(source.trim());
            }
        }
        errors.insert(error);
    }
    Some(errors)
}

/// How a build that fails with the change compares with the same build at `staging`.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Blame {
    /// `staging` has every error of the change.
    Staging,
    /// The change is at fault, or may be: why.
    Change(String),
}

/// Compares `errors`, those of a build that fails with the change, with `base`, what the check
/// that needs the build did at `staging`.
pub(super) fn blame(errors: &BTreeSet<String>, base: Option<&CheckVerdict>) -> Blame {
    let why = match base {
        Some(base) if base.build_failed => {
            if errors.is_empty() || base.compile_errors.is_empty() {
                "its build fails on staging too, but the compiler errors of the two builds are \
                 not known, so they could not be compared"
                    .to_owned()
            } else {
                let own: Vec<&str> = errors
                    .difference(&base.compile_errors)
                    .map(String::as_str)
                    .collect();
                if own.is_empty() {
                    return Blame::Staging;
                }
                format!(
                    "staging does not compile either, but this change has {} compiler errors \
                     that staging does not have:\n{}",
                    own.len(),
                    own[..own.len().min(NAMED)].join("\n")
                )
            }
        }
        Some(base) if base.absent => "the check is new or renamed in this change".to_owned(),
        Some(base) if base.outcome != Outcome::Incomplete => "its build succeeds on staging".into(),
        _ => "its build has no conclusive result on staging".to_owned(),
    };
    Blame::Change(why)
}

/// The checks a gate left out because their builds fail at `staging` in the same way.
#[derive(Default)]
pub(super) struct LeftBuilds {
    checks: Vec<CheckName>,
    rounds: u32,
}

impl LeftBuilds {
    /// `excused` without these checks. They say nothing about whether the base is the tip, as a
    /// check left to the replay does otherwise (see `super::older_base::on_older_base`).
    pub(super) fn others(&self, excused: &Excused) -> Excused {
        let mut others = excused.clone();
        others.retain(|check, _| !self.checks.contains(check));
        others
    }
}

/// What [`Landing::judge_builds`] made of a gate.
pub(super) enum Builds {
    /// No build failed, or this gate cannot judge it.
    Unjudged,
    /// `staging` has the same errors, and `excused` now names the checks. The gate runs again.
    LeftOut,
    /// The landing is refused.
    Refused,
}

impl Landing {
    /// Runs the checks of `gated` whose builds failed at the commit the change is based on. When
    /// each fails to build there with every error it has here, leaves them out, by adding them to
    /// `excused` under the landing ticket: a landing by verdict then judges them on its replay.
    /// `left` keeps those left out so far. On a base older than the tip nothing is compared,
    /// because the landing then gates again on the tip.
    pub(super) fn judge_builds(
        &self,
        ctx: &Context,
        pass: &Pass<'_>,
        gated: &mut GateRun,
        excused: &mut Excused,
        left: &mut LeftBuilds,
    ) -> Builds {
        let checks = gated.unbuilt_checks();
        if checks.is_empty() || pass.repair.is_some() || steps::stop_requested() {
            return Builds::Unjudged;
        }
        let Some(ticket) = pass.options.ticket.as_ref() else {
            return Builds::Unjudged;
        };
        if !pass.onto_tip && pass.replays {
            return Builds::Unjudged;
        }
        if let Some(own) = checks.iter().find(|check| pass.own.contains(check)) {
            gated.base = Some(format!("this ticket holds {own}, which has to pass"));
            return Builds::Refused;
        }
        let failures = &gated.run.failures;
        let errors: Vec<BTreeSet<String>> = checks
            .iter()
            .map(|check| {
                let failure = failures.iter().find(|failure| failure.check == *check);
                of_run(&gated.run, failure, &pass.tree.path)
            })
            .collect();
        // Nothing at `staging` could excuse a build whose errors are not known, or one after
        // several rounds.
        let known = errors.iter().all(|errors| !errors.is_empty());
        if !known || left.rounds >= ROUNDS {
            return Builds::Refused;
        }
        if let Some((check, at)) = own_lines::written_by_change(ctx, pass, &checks, &gated.run) {
            gated.base = Some(own_lines::why(&check, &at));
            return Builds::Refused;
        }
        let onto = &pass.rebased.onto;
        let question = Question {
            express: None,
            onto,
            ticket: Some(ticket),
            checks: &checks,
            // An open regression of the check does not excuse code that does not compile.
            refuses_regression: &|_| true,
            waits: true,
            passes: Passes::AtBase,
            retry: None,
        };
        let compared = self.compare_once(ctx, &question, |checks, settled| {
            self.at_base(ctx, pass, onto, checks, settled)
        });
        let compared = match compared {
            Ok(compared) => compared,
            Err(why) => {
                gated.base = Some(format!("not compared with the tip: {why}"));
                return Builds::Refused;
            }
        };
        if !compared.passed.is_empty() {
            evidence::refuse(gated, &checks, &compared);
            return Builds::Refused;
        }
        let mut said = Vec::new();
        let mut filed = None;
        for (check, errors) in checks.iter().zip(&errors) {
            let base = compared.verdicts.iter().find(|v| v.check == *check);
            if let Some(base) = base {
                filed = broken_build::report(ctx, Some(ticket), onto, base).or(filed);
            }
            if let Blame::Change(why) = blame(errors, base) {
                said.push(format!("{check} at {}: {why}", short(onto)));
            }
            if base.is_some_and(|v| matches!(v.outcome, Outcome::Pass | Outcome::Flaky)) {
                gated.passes_at_base.push(check.clone());
            }
        }
        if !said.is_empty() {
            let note = broken_build::filed_note(filed.as_ref(), Some(ticket));
            gated.base = Some(format!("{}{note}", said.join(". ")));
            return Builds::Refused;
        }
        if !Self::leave_to_replay(pass, &checks, excused) {
            return Builds::Refused;
        }
        left.checks.extend(checks);
        left.rounds += 1;
        Builds::LeftOut
    }
}

#[cfg(test)]
mod tests;
