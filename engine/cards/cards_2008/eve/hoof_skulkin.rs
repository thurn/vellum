// Generated from the card store by `just card header`: notes go below the end marker.
//! Hoof Skulkin {3}
//! Artifact Creature — Scarecrow, 2/2
//!
//! {3}: Target green creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 200cfe1b69fe: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HoofSkulkin
    .abilities(&[Ability::activated(Cost::mana(mana("{3}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::GREEN),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
