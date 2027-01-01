//! The cap on the life that Drain Life and Soul Burn gain: what their target had before the damage.

use crate::effect::Amount;
use crate::{Condition, CounterKind, Filter, Objects, Players, SpecIx, Types};

const TARGET: Objects = Objects::Target(SpecIx::new(0));
const TOUGHNESS: &Amount = &Amount::Toughness(TARGET);
const LOYALTY: &Amount = &Amount::Counters(TARGET, CounterKind::Loyalty);
const IS_CREATURE: &Condition = &Condition::Is(TARGET, Filter::Types(Types::CREATURE));

/// "The player's life total before the damage was dealt, the planeswalker's loyalty before the
/// damage was dealt, or the creature's toughness", for the first target. Every limit that the
/// target has applies, so a creature that is also a planeswalker gives the lesser of its
/// toughness and its loyalty.
pub const HAD_BEFORE_DAMAGE: Amount = Amount::Sum(
    // 0 for a target that is not a player, as the rest is for one that is.
    &Amount::Life(Players::Target(SpecIx::new(0))),
    &Amount::If {
        condition: &Condition::Is(TARGET, Filter::Types(Types::PLANESWALKER)),
        then: &Amount::If {
            condition: IS_CREATURE,
            // The lesser of the two: toughness less what it is over loyalty.
            then: &Amount::Difference(TOUGHNESS, &Amount::Difference(TOUGHNESS, LOYALTY)),
            otherwise: LOYALTY,
        },
        otherwise: &Amount::If {
            condition: IS_CREATURE,
            then: TOUGHNESS,
            // A battle has no such cap, so it saves far more than can be dealt to it.
            otherwise: &Amount::Times(255, &Amount::Counters(TARGET, CounterKind::Defense)),
        },
    },
);
