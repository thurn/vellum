//! Evidence kept from an executed check.

use super::{CheckName, CheckRun, Class, Failure, Family, Keyed, Outcome, ResultKey};

impl CheckRun {
    /// Every check passed (or was flaky), and every family and build could be used.
    pub fn passed(&self) -> bool {
        self.build_failures.is_empty()
            && self.incomplete_families.is_empty()
            && self.skipped == 0
            && self.unlisted.is_empty()
            && self
                .outcomes
                .iter()
                .all(|(_, o)| matches!(o, Outcome::Pass | Outcome::Flaky))
    }

    pub(super) fn count(&self, outcome: Outcome) -> usize {
        self.outcomes.iter().filter(|(_, o)| *o == outcome).count()
    }

    pub(super) fn finish(&mut self, check: &CheckName, outcome: Outcome, failure: Option<Failure>) {
        self.outcomes.push((check.clone(), outcome));
        self.failures.extend(failure);
    }

    pub(super) fn note_key(&mut self, key: &ResultKey, outcome: Outcome, class: Class) {
        match outcome {
            Outcome::Pass if matches!(class, Class::Land | Class::Idle) => {
                self.passed_keys.push(key.clone());
            }
            Outcome::Fail => self.failed_keys.push(key.clone()),
            _ => {}
        }
    }

    pub(super) fn finish_keyed(
        &mut self,
        keyed: &Keyed,
        family: &Family,
        outcome: Outcome,
        failure: Option<Failure>,
    ) {
        if family.builds || family.machine_relative {
            self.input_hashes
                .insert(keyed.key.check.clone(), keyed.key.hash.clone());
        }
        self.finish(&keyed.key.check, outcome, failure);
    }
}
