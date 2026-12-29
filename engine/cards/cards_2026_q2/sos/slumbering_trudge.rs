// Generated from the card store by `just card header`: notes go below the end marker.
//! Slumbering Trudge {X}{G}
//! Creature — Plant Beast, 6/6
//!
//! This creature enters with a number of stun counters on it equal to three minus X. If X is 2 or
//! less, it enters tapped. (If a permanent with a stun counter would become untapped, remove one
//! from it instead.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlumberingTrudge
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Stun,
            &Amount::Difference(&Amount::Fixed(3), &Amount::X),
        )),
        Ability::replacing(&Replacement::ENTERS_TAPPED)
            .only_if(&Condition::Compare(
                Amount::X,
                Comparison::AtMost,
                Amount::Fixed(2),
            ))
            .in_paragraph_before(),
    ])
    .card();
