// Generated from the card store by `just card header`: notes go below the end marker.
//! Ephara's Warden {3}{W}
//! Creature — Human Cleric, 1/2
//!
//! {T}: Tap target creature with power 3 or less.
// End of the generated card header.
// Provisional (unread 519bb27d778a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EpharasWarden
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(3)]),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
