// Generated from the card store by `just card header`: notes go below the end marker.
//! Intrepid Hero {2}{W}
//! Creature — Human Soldier, 1/1
//!
//! {T}: Destroy target creature with power 4 or greater.
// End of the generated card header.
// Phase draft 8d20602e2bd6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntrepidHero
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(4)]),
        ))
        .effect(&destroy(target()))])
    .card();
