//! Running the checks an agent named in a leased tree.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use ignite_core::ids::TreeId;
use ignite_core::protocol::Class;
use ignite_core::protocol::client::{Exit, Reply, Request};
use ignite_store::local::trees;

use super::{
    TreeVerb, built_lines, failure_lines, listed_line, options, ran_line, render, reply, split_args,
};
use crate::checks::express::{Asked, express_reply};
use crate::checks::named::{
    family_named, named_by, selection_lines, selectors, test_families, unlisted_lines,
};
use crate::checks::test_limit;
use crate::checks::time_lines::{Stopwatch, slow_line, took_line};
use crate::checks::{CheckRun, Checks, Failure, Prepared};
use crate::land::express::ExpressLane;
use crate::server::{Context, Verb};

/// A bare family name scopes the request to that family. Other names select matching
/// checks by substring or glob. The family's test limits still apply unless `--all` is given.
pub struct TestVerb {
    pub checks: Arc<Checks>,
    /// The machine's express lane, if it has one.
    pub express: Option<Arc<dyn ExpressLane>>,
}

/// The class of a run in `tree`. A finished landing waits for what a request to verify a staging
/// failure runs, so its builds and checks get the cores that a landing's own would.
fn class_in(checks: &Checks, tree: &TreeId) -> Class {
    let verifies = trees::verifies_staging(&checks.cache.conn(), tree.as_str()).unwrap_or(false);
    let class = if verifies { Class::Land } else { Class::Agent };
    crate::steps::set_class(class);
    class
}

impl Verb for TestVerb {
    fn name(&self) -> &'static str {
        "test"
    }

    fn run(&self, ctx: &Context, req: &Request) -> Reply {
        let mut current = ctx.clone();
        // Overdue audits tighten the gate, but scheduled sweeps keep running.
        // Use their committed policy so an author can still name a failed check.
        crate::manifests::refresh_schedule_policy(&mut current);
        let ctx = &current;
        let (words, flags) = split_args(&req.args);
        if words.is_empty() {
            return Reply::text(
                Exit::Usage,
                "usage: ignite test <names> [--rerun] [--all] [--all-matches] [--exact]",
            );
        }
        let mut options = options("test", req, flags.contains(&"--rerun"));
        let mut run = CheckRun::default();
        let started = Stopwatch::start(ctx);
        let measurement = crate::steps::timing::measure();
        let (checks, mut tree) = match self.tree(ctx, req) {
            Ok(opened) => opened,
            Err(reply) => return reply,
        };
        run.stage(ctx, "opening the tree", started);
        options.class = class_in(&checks, &tree.id);
        let all_matches = flags.contains(&"--all-matches");
        let exact = flags.contains(&"--exact");
        let (names, mut hints) = match select_words(&checks, &words, all_matches, exact) {
            Ok(selected) => selected,
            Err(reply) => return reply,
        };
        let words: Vec<_> = names.iter().map(String::as_str).collect();
        // An explicit substring search or exact selection skips the express lane.
        if !all_matches
            && !exact
            && let Some(reply) = express_reply(
                self.express.as_ref(),
                &checks,
                ctx,
                &tree,
                Asked::Named(&words),
            )
        {
            return explain(reply, &hints);
        }
        checks.select_focused_tests(&mut tree, &words);
        let finding = Stopwatch::start(ctx);
        let mut found = match test_families(&checks, ctx, &tree, &words, all_matches, &mut run) {
            Ok(found) => found,
            Err(reply) => return explain(reply, &hints),
        };
        run.stage(ctx, "finding families", finding);
        let listing = Stopwatch::start(ctx);
        let list = |named, run: &mut CheckRun, hints: &mut Vec<_>| {
            checks.prepare_named(ctx, &tree, &words, named, &options, run, hints)
        };
        let first = (found.families.clone(), found.scopes.clone());
        let mut prepared = list(first, &mut run, &mut hints);
        let mut unmatched = unmatched_words(&words, &prepared, exact);
        let failed_build = !run.listing_build_failures.is_empty();
        let bare_matched = unmatched
            .iter()
            .all(|w| named_by(&checks, &tree, w).is_some());
        if let Some(deferred) = found.second_round(bare_matched, failed_build) {
            prepared.extend(list((deferred, BTreeMap::new()), &mut run, &mut hints));
            unmatched = unmatched_words(&words, &prepared, exact);
        }
        run.stage(ctx, "listing", listing);
        let unlisted = run.left_unlisted();
        if !unmatched.is_empty() && !unlisted {
            return explain(
                Reply::text(
                    Exit::Usage,
                    format!("no check matches {}", unmatched.join(", ")),
                ),
                &hints,
            );
        }
        filter_prepared(&checks, &words, &mut prepared, &mut run, &mut hints, exact);
        for line in selection_lines(&checks, &words, &prepared) {
            crate::steps::step(&line.1);
            hints.push(line);
        }
        let all = flags.contains(&"--all");
        if let Some(reply) = test_limit::refusal(&checks, ctx, &tree, &prepared, &options, all) {
            return explain(reply, &hints);
        }
        let tip_mismatches = tip_key_mismatches(ctx, &checks, &tree.path, &prepared);
        let running = Stopwatch::start(ctx);
        checks.run_prepared(ctx, &tree, prepared, &options, &mut run);
        run.stage(ctx, "running", running);
        let mut lines = built_lines(&run);
        lines.extend(listed_line(&run));
        lines.extend(found.skipped_line());
        lines.extend(slow_line(&run));
        run.wait_time = measurement.finish();
        lines.extend(took_line(&run, started.seconds(ctx)));
        lines.push(("ran".to_owned(), ran_line(&run)));
        lines.extend(failure_lines(&run));
        lines.extend(unlisted_lines(&run, &unmatched));
        lines.extend(found.held_line());
        lines.extend(tip_mismatches);
        if let Some(first) = run.failures.first() {
            lines.push(("rerun".to_owned(), rerun_hint(first)));
        }
        explain(answered(reply(&run, render(&lines)), &unmatched), &hints)
    }
}

/// Drops each check of a family that `repeats` another when that family selected a check of
/// the same name, so one test does not run twice. A word with the repeating family's prefix
/// keeps it. Vellum's daily client interface sweep lists a seventh of the interface family's
/// checks, so a bare name ran those twice, about 20 minutes each in December 2026.
fn leave_out_repeats(
    checks: &Checks,
    words: &[&str],
    prepared: &mut [Prepared],
    exact: bool,
) -> Vec<(String, String)> {
    fn local(check: &str) -> &str {
        check.split_once(':').map_or(check, |(_, name)| name)
    }
    let mut hints = Vec::new();
    for (name, family) in checks.families() {
        let Some(other) = &family.repeats else {
            continue;
        };
        let covered: BTreeSet<String> = prepared
            .iter()
            .filter(|p| p.family == *other)
            .flat_map(|p| &p.keyed)
            .map(|k| local(k.listed.check.as_str()).to_owned())
            .collect();
        let mut left_out = 0;
        for repeating in prepared.iter_mut().filter(|p| p.family == name) {
            let before = repeating.keyed.len();
            repeating.keyed.retain(|k| {
                let check = k.listed.check.as_str();
                !covered.contains(local(check))
                    || words.iter().any(|w| {
                        family_named(checks, w) == Some(name) && matches_word(exact, w, check)
                    })
            });
            left_out += before - repeating.keyed.len();
        }
        if left_out > 0 {
            hints.push((
                "repeated".to_owned(),
                format!(
                    "Left out {left_out} {name} checks that {other} runs under the same names. \
                     `ignite test {name}:<name>` runs them in {name}."
                ),
            ));
        }
    }
    hints
}

/// A name that only a family left unlisted could hold did not run, so it did not pass.
fn answered(mut reply: Reply, unmatched: &[&str]) -> Reply {
    if !unmatched.is_empty() && reply.exit == Exit::Success {
        reply.exit = Exit::Usage;
    }
    reply
}

fn explain(mut reply: Reply, hints: &[(String, String)]) -> Reply {
    if !hints.is_empty() {
        // Keep formatter changes and failures at the top of the reply.
        if !reply.text.ends_with('\n') {
            reply.text.push('\n');
        }
        reply.text.push_str(&render(hints));
        if let Some(serde_json::Value::Object(json)) = &mut reply.json {
            json.insert("selectors".to_owned(), serde_json::json!(hints));
        }
    }
    reply
}

/// The command that runs `failure`'s check again after the agent's fix. A failure this run
/// confirmed is stored for its inputs on this machine, so a plain `ignite test` runs the check
/// once an edit changes them and otherwise answers at once with the same failure and output.
/// Only a failure the cache answered needs `--rerun` to run again on the same inputs. In the
/// week to 2026-12-12, the hint `ignite test --rerun <check>` after every failure led agents to
/// run about 120 checks again with nothing edited since the run that failed them.
fn rerun_hint(failure: &Failure) -> String {
    if failure.message.as_deref() == Some(crate::cache::FAILED_BEFORE) {
        format!("ignite test --rerun {}", failure.check)
    } else {
        format!("ignite test {}", failure.check)
    }
}

/// Reports when any selected check hashes differently here than the failing key recorded for the
/// tree's commit at the hub, so a pass here cannot clear that tip failure.
fn tip_key_mismatches(
    ctx: &Context,
    checks: &Checks,
    tree_path: &std::path::Path,
    prepared: &[Prepared],
) -> Vec<(String, String)> {
    let Ok(head) = checks.trees.head(tree_path) else {
        return Vec::new();
    };
    let Ok(Some(tip)) = ctx.hub.tip_failures_at(&head) else {
        return Vec::new();
    };
    let commit = head.as_str();
    let short_commit = &commit[..commit.len().min(9)];
    let mut lines = Vec::new();
    for family in prepared {
        for keyed in &family.keyed {
            let Some(recorded) = tip.checks.iter().find(|recorded| {
                recorded.check == keyed.key.check
                    && recorded.platform == keyed.key.platform
                    && recorded.hash != keyed.key.hash
            }) else {
                continue;
            };
            let local = keyed.key.hash.as_str();
            let remote = recorded.hash.as_str();
            lines.push((
                "tip key".to_owned(),
                format!(
                    "{} hashed to {} here, but tip {short_commit} recorded a failure under {}; \
                     a pass here does not clear that tip failure",
                    keyed.key.check,
                    &local[..local.len().min(12)],
                    &remote[..remote.len().min(12)],
                ),
            ));
        }
    }
    lines
}

/// The words that match no listed check of `prepared`, in their order.
fn unmatched_words<'w>(words: &[&'w str], prepared: &[Prepared], exact: bool) -> Vec<&'w str> {
    words
        .iter()
        .copied()
        .filter(|w| {
            !prepared.iter().any(|p| {
                p.keyed
                    .iter()
                    .any(|k| matches_word(exact, w, k.listed.check.as_str()))
                    || p.broken
                        .iter()
                        .any(|f| matches_word(exact, w, f.check.as_str()))
            })
        })
        .collect()
}

type Selection = (Vec<String>, Vec<(String, String)>);

fn select_words(
    checks: &Checks,
    words: &[&str],
    all_matches: bool,
    exact: bool,
) -> Result<Selection, Reply> {
    if exact {
        Ok((words.iter().map(|w| (*w).to_owned()).collect(), Vec::new()))
    } else {
        selectors(checks, words, all_matches)
    }
}

fn filter_prepared(
    checks: &Checks,
    words: &[&str],
    prepared: &mut [Prepared],
    run: &mut CheckRun,
    hints: &mut Vec<(String, String)>,
    exact: bool,
) {
    for family in prepared.iter_mut() {
        family.keep(
            |check| words.iter().any(|w| matches_word(exact, w, check.as_str())),
            run,
        );
    }
    hints.extend(leave_out_repeats(checks, words, prepared, exact));
}

fn matches_word(exact: bool, word: &str, check: &str) -> bool {
    if exact {
        word == check
    } else {
        matches(word, check)
    }
}

/// A whole family selector must start at the beginning of the check name, even if a
/// second selector made a check such as `other:family:case` available too.
fn matches(word: &str, check: &str) -> bool {
    if word
        .strip_suffix(':')
        .is_some_and(|prefix| !prefix.is_empty() && !prefix.contains([':', '*', '?']))
    {
        check.starts_with(word)
    } else {
        super::matches(word, check)
    }
}
