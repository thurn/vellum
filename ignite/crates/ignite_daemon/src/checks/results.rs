//! Evidence kept from an executed check.

use std::sync::Arc;

use ignite_core::ids::Oid;

use super::{CheckName, CheckRun, Class, Failure, Family, InputList, Keyed, Outcome};

/// The paths a completed check hashed and the extra listing patterns that can change them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct VerifiedInputs {
    pub(crate) paths: InputList<(String, Oid)>,
    pub(crate) comparison_patterns: Option<Arc<[String]>>,
}

impl CheckRun {
    /// Every check passed (or was flaky), and every family and build could be used.
    pub fn passed(&self) -> bool {
        self.answered(false)
    }

    /// [`CheckRun::passed`], where `faults` also accepts a check that failed: it has a verdict,
    /// which is all that coverage by an exploration family asks of it.
    pub(super) fn answered(&self, faults: bool) -> bool {
        self.build_failures.is_empty()
            && self.incomplete_families.is_empty()
            && self.skipped == 0
            && self.unlisted.is_empty()
            // A run that drops an incomplete check's outcome and keeps its failure has not passed.
            && self.failures.iter().all(|failure| match failure.outcome {
                Outcome::Pass | Outcome::Flaky => true,
                Outcome::Fail => faults,
                Outcome::Incomplete => false,
            })
            && self.outcomes.iter().all(|(_, o)| match o {
                Outcome::Pass | Outcome::Flaky => true,
                Outcome::Fail => faults,
                Outcome::Incomplete => false,
            })
    }

    pub(super) fn count(&self, outcome: Outcome) -> usize {
        self.outcomes.iter().filter(|(_, o)| *o == outcome).count()
    }

    pub(super) fn finish(&mut self, check: &CheckName, outcome: Outcome, failure: Option<Failure>) {
        self.outcomes.push((check.clone(), outcome));
        self.failures.extend(failure);
    }

    pub(super) fn note_key(
        &mut self,
        keyed: &Keyed,
        family: &Family,
        outcome: Outcome,
        class: Class,
    ) {
        let key = &keyed.key;
        if matches!(outcome, Outcome::Pass | Outcome::Fail) && keyed.reads.may_hit() {
            let listed = &keyed.listed;
            // A digest with no path declaration can depend on history or other state. A
            // per-check crate expression also cannot be checked against paths alone.
            let declared = !family.machine_relative
                && (listed.digest.is_none() || !family.digest_inputs.is_empty())
                && listed
                    .inputs
                    .iter()
                    .all(|path| !path.contains(':') && path != "crate-closure");
            self.verified_inputs.insert(
                key.check.clone(),
                VerifiedInputs {
                    paths: keyed.inputs.clone(),
                    comparison_patterns: declared.then(|| listed.inputs.clone()),
                },
            );
        }
        match outcome {
            Outcome::Pass if matches!(class, Class::Land | Class::Idle) => {
                self.passed_keys.push(key.clone());
            }
            Outcome::Fail => self.failed_keys.push(key.clone()),
            _ => {}
        }
    }

    pub(super) fn finish_cached(
        &mut self,
        keyed: &Keyed,
        family: &Family,
        train: bool,
        class: Class,
        hit: ignite_core::protocol::hub::CachedResult,
    ) {
        self.from_cache += 1;
        let failure = (hit.outcome == Outcome::Fail).then(|| Failure {
            check: keyed.listed.check.clone(),
            outcome: Outcome::Fail,
            at: None,
            message: Some(crate::cache::FAILED_BEFORE.to_owned()),
            output: hit.output,
            reason: None,
        });
        self.note_key(keyed, family, hit.outcome, class);
        self.finish_keyed(keyed, family, train, hit.outcome, failure);
    }

    pub(super) fn finish_keyed(
        &mut self,
        keyed: &Keyed,
        family: &Family,
        train: bool,
        outcome: Outcome,
        failure: Option<Failure>,
    ) {
        if train || family.builds || family.machine_relative {
            self.input_hashes
                .insert(keyed.key.check.clone(), keyed.key.hash.clone());
        }
        self.finish(&keyed.key.check, outcome, failure);
    }
}

impl CheckRun {
    pub(super) fn harness_fault(&mut self, keyed: &Keyed, failure: Option<Failure>) {
        if let Some(detail) = failure.as_ref().and_then(|f| f.message.as_ref()) {
            let evidence = ignite_core::tipround::shared::Harness {
                key: keyed.key.clone(),
                detail: detail.chars().take(512).collect(),
            };
            crate::steps::step(format!(
                "Harness advisory for {} · {}",
                keyed.key.check, evidence.detail
            ));
            self.advisories.insert(keyed.key.check.clone(), evidence);
        }
        self.finish(&keyed.key.check, Outcome::Incomplete, failure);
    }
}
