//! Upkeep switches off a failing check that no landing could be attributed to when a train's
//! repair window ends, and starts a new generation that verifies the head without it. A landing
//! on `staging` whose gate then passes the check switches it back on, but the train does not
//! carry that landing. On release train 4 (December 16) the next generation listed such checks
//! again, failed them again, and upkeep switched them off again, so the train never shipped.
//! The hub sends the checks it switched off for the train with each verification lease, and the
//! listing treats them as switched off whatever their switch now says.

use std::collections::HashSet;

use ignite_core::ids::CheckName;

use super::Attempt;
use crate::tip::TipSet;

impl Attempt {
    pub(super) fn leave_out_switched_off(&self, listing: &mut TipSet) {
        leave_out(&self.switched_off, listing);
    }
}

/// Moves each listed check in `switched_off` to the listing's switched-off checks. Batches are
/// cut over those too, so every host still cuts the same batches, but none is an obligation.
/// Like a check whose switch is off, one this machine cannot run is dropped.
fn leave_out(switched_off: &HashSet<CheckName>, listing: &mut TipSet) {
    if switched_off.is_empty() {
        return;
    }
    let (off, on): (Vec<_>, Vec<_>) = std::mem::take(&mut listing.checks)
        .into_iter()
        .partition(|check| switched_off.contains(&check.check));
    listing.checks = on;
    listing.off.extend(
        off.into_iter()
            .filter(|check| check.runnable || check.is_build()),
    );
}

#[cfg(test)]
mod tests {
    use ignite_core::ids::InputHash;
    use ignite_core::protocol::hub::ResultKey;

    use super::*;
    use crate::tip::{TipCheck, TipCheckKind};

    fn check(name: &str, runnable: bool) -> TipCheck {
        let check = CheckName::new(name).unwrap();
        TipCheck {
            family: check.family().to_owned(),
            key: ResultKey {
                check: check.clone(),
                hash: InputHash::new("a".repeat(64)).unwrap(),
                platform: None,
            },
            check,
            inputs: Vec::new().into(),
            runnable,
            reuse: true,
            machine_relative: false,
            kind: TipCheckKind::Other,
        }
    }

    fn names(checks: &[TipCheck]) -> Vec<&str> {
        checks.iter().map(|c| c.check.as_str()).collect()
    }

    #[test]
    fn a_check_switched_off_for_the_train_is_no_obligation_though_listed_as_on() {
        let mut listing = TipSet {
            checks: vec![
                check("unit:kept", true),
                check("unit:off", true),
                check("unit:elsewhere", false),
            ],
            off: vec![check("unit:already", true)],
            ..TipSet::default()
        };
        let switched_off = ["unit:off", "unit:elsewhere", "unit:unlisted"]
            .into_iter()
            .map(|name| CheckName::new(name).unwrap())
            .collect();

        leave_out(&switched_off, &mut listing);

        assert_eq!(names(&listing.checks), ["unit:kept"]);
        assert_eq!(names(&listing.off), ["unit:already", "unit:off"]);
    }
}
