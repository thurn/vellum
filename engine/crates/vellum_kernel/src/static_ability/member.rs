//! Which amounts of a static ability read each permanent it affects.
//!
//! Implements: none. The parent module says which amounts the layers read.

use super::{Amount, Objects, counted_for_each};

/// Whether `amount` is "its mana value", "its creature types", "its colors" or "each white mana
/// symbol in its mana cost", said of each permanent a
/// static ability affects ([`read_amounts`]), or is reckoned from one of them.
pub(super) fn reads_member(amount: &Amount) -> bool {
    if let Amount::Times(_, amount)
    | Amount::Plus(_, amount)
    | Amount::AtMost(_, amount)
    | Amount::DividedBy { of: amount, .. }
    | Amount::Half { of: amount, .. }
    | Amount::Fraction { of: amount, .. } = amount
    {
        reads_member(amount)
    } else if let Amount::Sum(a, b) = amount {
        reads_member(a) || reads_member(b)
    } else {
        matches!(
            amount,
            Amount::ManaValue(Objects::Those)
                | Amount::CreatureTypesOf(Objects::Those)
                | Amount::ColorsOf(Objects::Those)
                | Amount::ManaSymbols {
                    objects: Objects::Those,
                    ..
                }
                | Amount::AttacksThisTurn(Objects::Those)
                | Amount::BushidoPoints(Objects::Those)
                | Amount::Counters(Objects::Those | Objects::ExceptThose(_), _)
        ) || matches!(amount, Amount::Count(objects) if counted_for_each(objects, &|_| true).is_some())
    }
}
