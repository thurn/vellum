// Generated from the card store by `just card header`: notes go below the end marker.
//! Daring Mechanic {2}{W}
//! Creature — Human Artificer, 3/3
//!
//! {3}{W}: Put a +1/+1 counter on target Mount or Vehicle.
// End of the generated card header.
// Provisional (unread 973fde12e120, rulings, ui): `just set debt` says what is left to settle.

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
