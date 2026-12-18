//! The parts of its verdicts a train round posts to the hub while it runs (see
//! [`ignite_core::tipround::shared::train::partial`]).
//!
//! A round used to report its evidence only when it ended, so a first round of over an hour
//! showed no progress, and upkeep filed a stall ticket for a platform that was working. Now the
//! round lists its obligations into a [`Sink`], each finished batch adds its passes, and a thread
//! posts what has gathered every [`EVERY_SECONDS`]. A post with nothing new still tells the hub
//! the round is alive. The round's final evidence still settles the platform, and it contains
//! every key a post carried, because a post carries only obligations of this listing and passes
//! whose input hash is the obligation's, which the final evidence records the same way.
//!
//! A batch's failures are gathered the same way, but posted at once, from the family's own
//! thread, so that the hub files the repair ticket while the round runs (see
//! [`ignite_core::tipround::shared::train::partial`]). A failed build check is left to the final
//! evidence, which reports a broken build apart from other failures.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Mutex, PoisonError, mpsc};
use std::time::Duration;

use ignite_core::ids::InputHash;
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::tipround::shared::train::Action;
use ignite_core::tipround::shared::train::partial::{EVERY_SECONDS, PART_KEYS, Part};
use ignite_core::traits::Result;

use super::super::{TipRun, TipVerifier};
use super::lease::Claim;
use super::send;
use crate::server::Context;

/// The keys a round has gathered and not yet posted.
#[derive(Default)]
pub(in crate::tip) struct Sink {
    pending: Mutex<Pending>,
    /// Held while posting, so that a post of failures from a family's thread and the timed post
    /// send their parts in the order they were taken: obligations before their verdicts.
    posting: Mutex<()>,
}

#[derive(Default)]
struct Pending {
    /// The policy the round verifies under, once its claim has said. Nothing is posted before.
    policy_hash: Option<InputHash>,
    /// Whether the round posts keys. Not until it has listed its obligations, and never in a
    /// round whose listing replaced the obligations the hub recorded, which only the final
    /// evidence may do.
    keys: bool,
    required: VecDeque<ResultKey>,
    passed: VecDeque<ResultKey>,
    failed: VecDeque<ResultKey>,
}

impl Sink {
    fn pending(&self) -> std::sync::MutexGuard<'_, Pending> {
        self.pending.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Starts posting under `policy_hash`, only that the round is alive until it lists.
    pub(super) fn begin(&self, policy_hash: InputHash) {
        self.pending().policy_hash = Some(policy_hash);
    }

    /// The round has listed its obligations, `required`, and found `cached` verdicts for some.
    /// A round whose listing replaced the hub's obligations (`relisted`) posts no keys.
    pub(super) fn list(
        &self,
        relisted: bool,
        required: &[ResultKey],
        cached: &HashMap<ResultKey, TipRun>,
    ) {
        if relisted {
            return;
        }
        let mut pending = self.pending();
        pending.keys = true;
        pending.required.extend(required.iter().cloned());
        let passed = cached
            .iter()
            .filter(|(_, run)| run.outcome == Outcome::Pass);
        pending.passed.extend(passed.map(|(key, _)| key.clone()));
    }

    /// Adds passes from a finished batch, once the round has listed its obligations.
    pub(in crate::tip) fn passed(&self, keys: impl IntoIterator<Item = ResultKey>) {
        let mut pending = self.pending();
        if pending.keys {
            pending.passed.extend(keys);
        }
    }

    /// Adds failures from a finished batch, once the round has listed its obligations.
    fn failed(&self, keys: impl IntoIterator<Item = ResultKey>) {
        let mut pending = self.pending();
        if pending.keys {
            pending.failed.extend(keys);
        }
    }

    /// Takes what has gathered as parts of at most [`PART_KEYS`] keys, obligations first, or one
    /// part without keys when nothing has. `None` before the claim gave a policy.
    fn take(&self) -> Option<Vec<Part>> {
        let mut pending = self.pending();
        let policy_hash = pending.policy_hash.clone()?;
        let mut parts = Vec::new();
        loop {
            let mut part = Part {
                policy_hash: policy_hash.clone(),
                required: Vec::new(),
                passed: Vec::new(),
                failed: Vec::new(),
            };
            let from_required = pending.required.len().min(PART_KEYS);
            part.required
                .extend(pending.required.drain(..from_required));
            let from_passed = pending.passed.len().min(PART_KEYS - from_required);
            part.passed.extend(pending.passed.drain(..from_passed));
            let from_failed = pending
                .failed
                .len()
                .min(PART_KEYS - from_required - from_passed);
            part.failed.extend(pending.failed.drain(..from_failed));
            let last = pending.required.is_empty()
                && pending.passed.is_empty()
                && pending.failed.is_empty();
            if !part.is_empty() || parts.is_empty() {
                parts.push(part);
            }
            if last {
                return Some(parts);
            }
        }
    }

    /// Puts back parts that were not posted, ahead of anything gathered since.
    fn restore(&self, parts: impl DoubleEndedIterator<Item = Part>) {
        let mut pending = self.pending();
        for part in parts.rev() {
            for key in part.failed.into_iter().rev() {
                pending.failed.push_front(key);
            }
            for key in part.passed.into_iter().rev() {
                pending.passed.push_front(key);
            }
            for key in part.required.into_iter().rev() {
                pending.required.push_front(key);
            }
        }
    }
}

/// Posts what `sink` has gathered. A part the hub did not take goes back to the sink with the
/// parts after it, for the next post. A part it took twice changes nothing.
fn post(ctx: &Context, claim: &Claim, sink: &Sink) {
    let _posting = sink.posting.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(parts) = sink.take() else {
        return;
    };
    let mut parts = parts.into_iter();
    while let Some(part) = parts.next() {
        let sent = claim.with_lease(ctx, |lease| {
            send(
                ctx,
                Action::Partial {
                    lease,
                    part: part.clone(),
                },
            )
        });
        if let Err(error) = sent {
            eprintln!("ignite: could not post the train round's verdicts so far: {error}");
            sink.restore(std::iter::once(part).chain(parts));
            return;
        }
    }
}

impl TipVerifier {
    /// Posts a train round's failures from a finished batch at once, so that the hub files their
    /// repair ticket before the round ends. A failed build check is left to the round's final
    /// evidence, which reports a broken build apart from other failures.
    pub(in crate::tip) fn post_train_failures(&self, ctx: &Context, failed: Vec<ResultKey>) {
        let Some(attempt) = self.train.as_ref().filter(|_| !failed.is_empty()) else {
            return;
        };
        let builds: HashSet<_> = self.round_builds.iter().map(|c| &c.key).collect();
        let sink = &attempt.partial;
        sink.failed(failed.into_iter().filter(|key| !builds.contains(key)));
        post(ctx, &attempt.claim, sink);
    }
}

/// Runs `run` while a thread posts what `sink` gathers, once as the round starts and then every
/// [`EVERY_SECONDS`], until `run` returns or the lease is lost. The first post tells the hub at
/// once that a round is under way, so one that dies early is a stall after the same half hour.
/// Nothing is posted after `run` returns, so the round's final evidence is the last word.
pub(super) fn posting<T>(
    ctx: &Context,
    claim: &Claim,
    sink: &Sink,
    run: impl FnOnce() -> Result<T>,
) -> Result<T> {
    std::thread::scope(|threads| {
        let (done, wait) = mpsc::channel::<()>();
        threads.spawn(move || {
            let every = Duration::from_secs(EVERY_SECONDS);
            loop {
                post(ctx, claim, sink);
                if claim.is_lost()
                    || !matches!(
                        wait.recv_timeout(every),
                        Err(mpsc::RecvTimeoutError::Timeout)
                    )
                {
                    break;
                }
            }
        });
        let result = run();
        drop(done);
        result
    })
}

#[cfg(test)]
mod tests {
    use ignite_core::config::Os;

    use super::*;

    fn key(index: usize) -> ResultKey {
        ResultKey {
            check: format!("unit:check{index}").parse().unwrap(),
            hash: "a".repeat(64).parse().unwrap(),
            platform: Some(Os::Macos),
        }
    }

    fn sizes(parts: &[Part]) -> Vec<(usize, usize)> {
        parts
            .iter()
            .map(|part| (part.required.len(), part.passed.len()))
            .collect()
    }

    #[test]
    fn a_round_posts_bounded_parts_obligations_first_and_keeps_what_failed() {
        let sink = Sink::default();
        assert!(sink.take().is_none(), "nothing is posted before the claim");
        sink.begin("c".repeat(64).parse().unwrap());
        sink.passed([key(0)]);
        assert_eq!(sizes(&sink.take().unwrap()), [(0, 0)], "alive, not listed");

        let required: Vec<_> = (0..PART_KEYS + 10).map(key).collect();
        let cached = TipRun {
            advisory: None,
            check: key(1).check,
            input_hash: Some(key(1).hash),
            failure_key: None,
            outcome: Outcome::Pass,
            output: None,
            reason: None,
            build: None,
        };
        sink.list(true, &required, &HashMap::new());
        assert_eq!(
            sizes(&sink.take().unwrap()),
            [(0, 0)],
            "a relisted round posts no keys"
        );
        sink.list(false, &required, &[(key(1), cached)].into());
        sink.passed([key(2), key(3)]);
        let parts = sink.take().unwrap();
        assert_eq!(sizes(&parts), [(PART_KEYS, 0), (10, 3)]);
        assert_eq!(parts[1].passed, [key(1), key(2), key(3)]);

        // The second part was not posted. It goes back ahead of a pass gathered since.
        sink.passed([key(4)]);
        sink.restore(parts.into_iter().skip(1));
        let again = sink.take().unwrap();
        assert_eq!(sizes(&again), [(10, 4)]);
        assert_eq!(again[0].passed, [key(1), key(2), key(3), key(4)]);
        assert_eq!(sizes(&sink.take().unwrap()), [(0, 0)]);
    }
}
