// Generated from the card store by `just card header`: notes go below the end marker.
//! Lawbringer {2}{W}
//! Creature — Kor Rebel, 2/2
//!
//! {T}, Sacrifice this creature: Exile target red creature.
// End of the generated card header.
// Phase draft a6634fa5b51f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Lawbringer
    .abilities(&[Ability::activated(tap_and_sacrifice())
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::RED)]),
        ))
        .effect(&exile(target()))])
    .card();
