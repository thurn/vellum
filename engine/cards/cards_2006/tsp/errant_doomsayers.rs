// Generated from the card store by `just card header`: notes go below the end marker.
//! Errant Doomsayers {1}{W}
//! Creature — Human Rebel, 1/1
//!
//! {T}: Tap target creature with toughness 2 or less.
// End of the generated card header.
// Provisional (unread 1bee0bf71fb0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ErrantDoomsayers
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), toughness_at_most(2)]),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
