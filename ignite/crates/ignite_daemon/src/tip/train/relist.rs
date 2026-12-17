//! How a round reconciles a new listing of the head with the obligations the hub recorded.

use std::collections::HashSet;

use ignite_core::protocol::hub::CachedResult;
use ignite_core::tipround::shared::train::Evidence;

use super::super::TipCheck;
use super::Attempt;

/// A check switched off, or an Ignite deployed during the train that lists a family differently,
/// can drop a key the hub recorded for this head or change its input hash. Refusing the round
/// then left the platform unable to report again on this head, so the train stalled with no
/// failure and no alert. Report the current listing instead: the hub replaces the obligations
/// but keeps every verdict that is still required, and refuses to drop a failed check.
/// Keeps the first of each result key. A family can list the same check twice with the same
/// inputs, as `oracle` did when a card file and a shared library both held a scenario of the
/// same name. That is one obligation, and the hub refuses evidence that names a check twice.
pub(in crate::tip) fn distinct_keys(checks: Vec<TipCheck>) -> Vec<TipCheck> {
    let mut seen = HashSet::new();
    checks
        .into_iter()
        .filter(|check| seen.insert(check.key.clone()))
        .collect()
}

/// Returns the checks to verify: the listing without a check whose failure the relisting kept.
pub(super) fn relist(
    evidence: &mut Evidence,
    checks: Vec<TipCheck>,
    cached: Vec<Option<CachedResult>>,
    attempt: &mut Attempt,
) -> (Vec<TipCheck>, Vec<Option<CachedResult>>) {
    let listed: HashSet<_> = checks.iter().map(|c| &c.key).collect();
    let missing: Vec<_> = evidence
        .required
        .iter()
        .filter(|key| !listed.contains(key))
        .collect();
    if missing.is_empty() {
        evidence.required = checks.iter().map(|c| c.key.clone()).collect();
        return (checks, cached);
    }
    let examples: Vec<_> = missing
        .iter()
        .take(5)
        .map(|key| format!("{} {}", key.check, &key.hash.as_str()[..10]))
        .collect();
    eprintln!(
        "ignite: train {} generation {} on {}: {} recorded obligations are no longer listed \
         ({}); reporting the new listing",
        evidence.pin.train.0,
        evidence.pin.generation,
        evidence.platform,
        missing.len(),
        examples.join(", "),
    );
    evidence.passed.retain(|key| listed.contains(key));
    attempt.relisted = true;
    // A failed check stays an obligation even after it is no longer listed, so a relisting
    // never clears a failure that holds the train.
    let unlisted_failures: Vec<_> = evidence
        .failed
        .iter()
        .filter(|key| !listed.contains(key))
        .cloned()
        .collect();
    // A failed check listed again under a new input hash is still that failure. Listing both keys
    // named the check twice, which the hub refuses, so every later round on the head was refused.
    // The failed key stays and the rehashed one is neither required nor run.
    let held: HashSet<_> = unlisted_failures
        .iter()
        .map(|key| (key.check.clone(), key.platform))
        .collect();
    let (checks, cached): (Vec<_>, Vec<_>) = checks
        .into_iter()
        .zip(cached)
        .filter(|(c, _)| !held.contains(&(c.key.check.clone(), c.key.platform)))
        .unzip();
    evidence.required = checks.iter().map(|c| c.key.clone()).collect();
    evidence.required.extend(unlisted_failures);
    (checks, cached)
}
