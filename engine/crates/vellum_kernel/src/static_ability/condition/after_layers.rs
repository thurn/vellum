//! Which results of the layers a condition reads, and what it may read once every layer has
//! applied.
//!
//! Implements: none. Validates conditions for the callers of the parent module.

use vellum_card::{Amount, Condition};

use super::counted::{Counted, counted, different_powers};
use super::library_top::asked_of_top;
use super::{reads_results, supported};

/// Whether the only layer result `condition` reads is who controls each permanent: it
/// asks what the top card of a player's library is, or
/// compares a devotion ([`Amount::Devotion`]) with a number. Devotion counts the mana costs of
/// the permanents a player controls, which copy effects alone change before the layers apply
/// (see CR 700.5a), so of the layers' results it reads only their controllers.
pub fn reads_only_controller(condition: &Condition) -> bool {
    let read = |amount: &Amount| {
        matches!(
            counted(amount),
            Some(Counted::Devotion(_) | Counted::Number(_))
        )
    };
    if let Condition::Compare(left, _, right) = condition {
        read(left) && read(right) && reads_results(condition)
    } else if let Condition::Not(condition) = condition {
        reads_only_controller(condition)
    } else {
        asked_of_top(condition).is_some()
    }
}

/// Whether [`super::holds`] reads `condition` once every layer has applied, as a static ability's
/// rule change for players is (see [CR 613.11]): "These effects are applied after all other
/// continuous effects have been applied." Besides what [`supported`] accepts, it may compare
/// the number of different powers among permanents, as coven does
/// ([`Amount::Distinct`] of powers).
///
/// [CR 613.11]: https://yawgatog.com/resources/magic-rules/#R61311
pub(crate) fn supported_after_layers(condition: &Condition) -> bool {
    let amount = |amount: &Amount| counted(amount).is_some() || different_powers(amount).is_some();
    if let Condition::Compare(left, _, right) = condition {
        amount(left) && amount(right)
    } else if let Condition::Not(condition) = condition {
        supported_after_layers(condition)
    } else if let Condition::All(conditions) | Condition::Any(conditions) = condition {
        conditions.iter().all(supported_after_layers)
    } else {
        supported(condition)
    }
}
