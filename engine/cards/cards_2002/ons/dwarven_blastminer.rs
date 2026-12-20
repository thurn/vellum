// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Blastminer {1}{R}
//! Creature — Dwarf, 1/1
//!
//! {2}{R}, {T}: Destroy target nonbasic land.
//! Morph {R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time
//! for its morph cost.)
// End of the generated card header.
// Phase draft 4671c649e88e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DwarvenBlastminer
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{R}")))])
    .card();
