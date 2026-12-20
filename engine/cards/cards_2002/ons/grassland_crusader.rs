// Generated from the card store by `just card header`: notes go below the end marker.
//! Grassland Crusader {5}{W}
//! Creature — Human Cleric Soldier, 2/4
//!
//! {T}: Target Elf or Soldier creature gets +2/+2 until end of turn.
// End of the generated card header.
// Phase draft 0c8554d7c9e3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrasslandCrusader
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Elf),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Soldier),
                ]),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))])
    .card();
