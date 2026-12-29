//! Runs the original failing checks of a deferred landing at the head of a train that could not
//! exclude it. The hub asks for this before it holds the train, because a landing in the same cut
//! may already have fixed the failure.

use ignite_core::config::Os;
use ignite_core::ids::{CheckName, Commit};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::tipround::shared::train::{Action, Record, reruns};
use ignite_core::traits::{Error, Result};

use super::{Claim, require_running, send};
use crate::server::Context;
use crate::tip::{TipOutcome, TipVerifier};

/// The results that passed at the head, and why the other checks have none.
#[derive(Default)]
struct Answer {
    passed: Vec<ResultKey>,
    problems: Vec<String>,
}

impl TipVerifier {
    /// Runs the checks that `record`'s train waits for on `os` and reports each result. A check
    /// that cannot run is reported too, since the hub then holds the train. A round that was
    /// stopped, or lost its lease, reports nothing, and a later round runs the checks.
    pub(super) fn recheck(
        &mut self,
        ctx: &Context,
        claim: &Claim,
        record: &Record,
        os: Os,
    ) -> Result<TipOutcome> {
        let owed = record
            .recheck()
            .and_then(|recheck| recheck.waiting.get(&os))
            .ok_or_else(|| Error::Conflict("the train no longer waits for a recheck".into()))?;
        let head = &record.pin.head;
        let answer = claim.renewing(ctx, self.renew_every, || self.rerun(ctx, head, owed));
        require_running()?;
        self.require_machine_on()?;
        let Answer { passed, problems } = match answer {
            Err(error) if claim.is_lost() => return Err(error),
            Err(error) => Answer {
                passed: Vec::new(),
                problems: vec![format!("The {os} verifier could not run them: {error}")],
            },
            Ok(answer) => answer,
        };
        claim.with_lease(ctx, |lease| {
            send(
                ctx,
                Action::Rechecked {
                    lease,
                    passed,
                    problems,
                },
            )
        })?;
        Ok(TipOutcome::Recovered)
    }

    /// Runs `owed` at `head` without using a stored result. A pass counts only for the inputs that
    /// `head` lists for the check on the platform where it failed.
    fn rerun(&mut self, ctx: &Context, head: &Commit, owed: &[ResultKey]) -> Result<Answer> {
        let names: Vec<CheckName> = owed.iter().map(|key| key.check.clone()).collect();
        let listing = self.undo_checks(ctx, head, &names)?;
        self.record_preflight(ctx, &listing);
        let mut answer = Answer::default();
        let mut listed = Vec::new();
        for original in owed {
            let found = listing
                .checks
                .iter()
                .find(|c| c.runnable && c.check == c.key.check && reruns(&c.key, original));
            match found {
                Some(check) => listed.push(&check.key),
                None => answer
                    .problems
                    .push(format!("{} is not listed at {head}.", original.check)),
            }
        }
        if listed.is_empty() {
            return Ok(answer);
        }
        let names: Vec<CheckName> = listed.iter().map(|key| key.check.clone()).collect();
        let runs = self.try_probe(ctx, head, &names, true)?;
        for key in listed {
            let run = runs.iter().find(|run| run.check == key.check);
            match run.map(|run| (run.outcome, run.input_hash.as_ref())) {
                Some((Outcome::Pass, Some(hash))) if *hash == key.hash => {
                    answer.passed.push(key.clone());
                }
                Some((Outcome::Pass, _)) => answer.problems.push(format!(
                    "{} passed for other inputs than {head}'s.",
                    key.check
                )),
                Some((Outcome::Fail, _)) => answer
                    .problems
                    .push(format!("{} still fails at {head}.", key.check)),
                _ => answer
                    .problems
                    .push(format!("{} ended without a verdict at {head}.", key.check)),
            }
        }
        Ok(answer)
    }
}
