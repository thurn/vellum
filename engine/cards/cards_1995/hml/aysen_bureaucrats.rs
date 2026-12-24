// Generated from the card store by `just card header`: notes go below the end marker.
//! Aysen Bureaucrats {1}{W}
//! Creature — Human Advisor, 1/1
//!
//! {T}: Tap target creature with power 2 or less.
// End of the generated card header.
// Provisional (unread 6860beb03855, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AysenBureaucrats
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(2)]),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
