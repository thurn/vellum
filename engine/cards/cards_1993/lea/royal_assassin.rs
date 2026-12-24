// Generated from the card store by `just card header`: notes go below the end marker.
//! Royal Assassin {1}{B}{B}
//! Creature — Human Assassin, 1/1
//!
//! {T}: Destroy target tapped creature.
// End of the generated card header.
// Provisional (unread 26532aef2cf5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoyalAssassin
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
        ))
        .effect(&destroy(target()))])
    .card();
