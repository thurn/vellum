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
    } else if let Amount::Sum(a, b) | Amount::Difference(a, b) = amount {
        reads_member(a) || reads_member(b)
    } else {
        matches!(
            amount,
            Amount::ManaValue(Objects::Those)
                | Amount::Toughness(Objects::Those)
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

/// Whether an amount of `spec`, an effect of layer 7c, reads the toughness of each permanent it
/// affects: "Y is equal to X or to enchanted creature's toughness minus 1, whichever is smaller".
/// What such an effect does changes with each other effect or counter of that layer, so it depends on
/// them all (see [CR 613.8a]) and applies after them (see [CR 613.8b]): "An effect dependent on one or more
/// other effects waits to apply until just after all of those effects have been applied."
///
/// [CR 613.8a]: https://yawgatog.com/resources/magic-rules/#R6138a
/// [CR 613.8b]: https://yawgatog.com/resources/magic-rules/#R6138b
pub fn reads_own_toughness(spec: &vellum_card::LayerSpec) -> bool {
    let mut found = false;
    for modification in spec.modifications {
        let Some((power, toughness)) = modification.pt_amounts() else {
            continue;
        };
        for amount in [power, toughness].into_iter().flatten() {
            amount.walk(&mut |node| {
                found |= matches!(
                    node,
                    vellum_card::Node::Amount(Amount::Toughness(Objects::Those))
                );
            });
        }
    }
    found
}
