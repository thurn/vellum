// Generated from the card store by `just card header`: notes go below the end marker.
//! Mine Bearer {2}{W}
//! Creature — Human Soldier, 1/1
//!
//! {T}, Sacrifice this creature: Destroy target attacking creature.
// End of the generated card header.
// Phase draft 4cc335b0cf35: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MineBearer
    .abilities(&[Ability::activated(tap_and_sacrifice())
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&destroy(target()))])
    .card();
