// Generated from the card store by `just card header`: notes go below the end marker.
//! Royal Assassin {1}{B}{B}
//! Creature — Human Assassin, 1/1
//!
//! {T}: Destroy target tapped creature.
// End of the generated card header.
// Phase draft 26532aef2cf5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoyalAssassin
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
        ))
        .effect(&destroy(target()))])
    .card();
