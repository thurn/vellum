// Generated from the card store by `just card header`: notes go below the end marker.
//! Foggy Swamp Vinebender {3}{G}
//! Creature — Human Plant Ally, 4/3
//!
//! This creature can't be blocked by creatures with power 2 or less.
//! Waterbend {5}: Put a +1/+1 counter on this creature. Activate only during your turn. (While
//! paying a waterbend cost, you can tap your artifacts and creatures to help. Each one pays for
//! {1}.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FoggySwampVinebender
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&power_at_most(2)),
        )),
        Ability::activated(Cost::of(ManaCost::generic(5), &[CostPart::waterbend(5)]))
            .during_your_turn()
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
