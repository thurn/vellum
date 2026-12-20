// Generated from the card store by `just card header`: notes go below the end marker.
//! Daring Mechanic {2}{W}
//! Creature — Human Artificer, 3/3
//!
//! {3}{W}: Put a +1/+1 counter on target Mount or Vehicle.
// End of the generated card header.
// Phase draft 973fde12e120: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaringMechanic
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{W}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Mount),
                Filter::Subtype(Subtype::Vehicle),
            ]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
