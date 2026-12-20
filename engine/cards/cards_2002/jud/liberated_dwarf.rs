// Generated from the card store by `just card header`: notes go below the end marker.
//! Liberated Dwarf {R}
//! Creature — Dwarf, 1/1
//!
//! {R}, Sacrifice this creature: Target green creature gets +1/+0 and gains first strike until end
//! of turn.
// End of the generated card header.
// Phase draft cb16ff69426e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LiberatedDwarf
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colors(Colors::GREEN),
                ]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::FIRST_STRIKE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
