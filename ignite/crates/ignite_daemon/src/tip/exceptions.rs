//! The candidate can omit only exact keys confirmed by the hub. An
//! advisory describes a failed harness and never supplies a pass.
use super::{
    CheckName, Commit, Context, HashMap, HashSet, Outcome, ResultKey, TipCheck, TipRun, TipVerifier,
};
use ignite_core::tipround::shared::Command;
use std::borrow::Cow;

#[derive(Default)]
pub(super) struct Exceptions {
    pub nightly: Vec<ResultKey>,
    pub advisories: Vec<ResultKey>,
}

/// Files each run's outcome under the key of the runnable check it names.
/// The outputs of these runs are files this machine wrote, so `own` remembers them for [`tail`].
pub(super) fn settle_runs(
    checks: &[TipCheck],
    runs: Vec<TipRun>,
    verdicts: &mut HashMap<ResultKey, TipRun>,
    own: &mut HashSet<String>,
) {
    for run in runs {
        own.extend(run.output.clone());
        if let Some(check) = checks.iter().find(|c| c.runnable && c.check == run.check)
            && (!(check.is_build() || check.machine_relative)
                || run.outcome == Outcome::Incomplete
                || run.input_hash.as_ref() == Some(&check.key.hash))
        {
            verdicts.insert(check.key.clone(), run);
        }
    }
}

impl TipVerifier {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn obligations<'a>(
        &mut self,
        ctx: &Context,
        tip: &Commit,
        checks: &'a [TipCheck],
        verdicts: &HashMap<ResultKey, TipRun>,
        regressions: &HashSet<CheckName>,
        after: impl Fn(&TipCheck) -> bool,
        full: bool,
    ) -> ignite_core::traits::Result<Cow<'a, [TipCheck]>> {
        self.exceptions = Exceptions::default();
        if ctx.config.effective_train().is_some() || !ctx.config.family_shares() || !full {
            return Ok(Cow::Borrowed(checks));
        }
        let mandatory = |c: &TipCheck| {
            c.is_build()
                || !c.reuse
                || self.displaced_catches.contains(&c.check)
                || regressions.contains(&c.check)
                || ctx.config.rules.is_protected(c.check.as_str())
        };
        let faults: Vec<_> = checks
            .iter()
            .filter(|c| c.runnable && !mandatory(c))
            .filter_map(|c| {
                let run = verdicts.get(&c.key)?;
                let fault = run.advisory.as_ref()?;
                (run.outcome == Outcome::Incomplete && fault.key == c.key).then(|| fault.clone())
            })
            .collect();
        let Some(platform) = self.canonical_platform(ctx) else {
            return Ok(Cow::Borrowed(checks));
        };
        let reply = self.request(
            ctx,
            Command::Harness {
                commit: tip.clone(),
                platform,
                faults,
            },
        )?;
        let advisory: HashSet<_> = reply.advisories.into_iter().collect();
        let mut skipped = HashSet::new();
        for c in checks.iter().filter(|c| !mandatory(c)) {
            let run = verdicts.get(&c.key);
            if advisory.contains(&c.key)
                && (run.is_none() && !c.runnable
                    || run.is_some_and(|r| r.advisory.as_ref().is_some_and(|a| a.key == c.key)))
            {
                self.exceptions.advisories.push(c.key.clone());
                skipped.insert(&c.key);
            } else if !c.witness() && after(c) && run.is_none() {
                self.exceptions.nightly.push(c.key.clone());
                skipped.insert(&c.key);
            }
        }
        if skipped.is_empty() {
            return Ok(Cow::Borrowed(checks));
        }
        Ok(Cow::Owned(
            checks
                .iter()
                .filter(|c| !skipped.contains(&c.key))
                .cloned()
                .collect(),
        ))
    }
}

pub(super) fn regression_passes(
    checks: &[TipCheck],
    regressions: &HashSet<CheckName>,
    verdicts: &HashMap<ResultKey, TipRun>,
) -> Vec<ResultKey> {
    checks
        .iter()
        .filter(|check| regressions.contains(&check.check))
        .filter(|check| {
            verdicts
                .get(&check.key)
                .is_some_and(|run| matches!(run.outcome, Outcome::Pass | Outcome::Flaky))
        })
        .map(|check| check.key.clone())
        .collect()
}

/// The checks with an open regression ticket, and those a landing retired as deleted. A retired
/// check is not a regression a failure here would be filed under, but this round's listing
/// settles whether it was deleted (see `promotion::regression_listings`). A candidate cannot
/// decide without the list, so only a round outside one goes on when the hub cannot give it.
pub(super) fn open_regressions(
    ctx: &Context,
    shared: bool,
) -> ignite_core::traits::Result<(HashSet<CheckName>, HashSet<CheckName>)> {
    let open = ctx.hub.open_regressions();
    let (retiring, open): (Vec<_>, Vec<_>) = (if shared {
        open?
    } else {
        open.unwrap_or_default()
    })
    .into_iter()
    .partition(|regression| regression.retiring);
    let names = |list: Vec<ignite_core::protocol::hub::OpenRegression>| {
        list.into_iter()
            .map(|regression| regression.check)
            .collect()
    };
    Ok((names(open), names(retiring)))
}
