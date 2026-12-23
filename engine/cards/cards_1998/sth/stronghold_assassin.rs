// Generated from the card store by `just card header`: notes go below the end marker.
//! Stronghold Assassin {1}{B}{B}
//! Creature — Phyrexian Zombie Assassin, 2/1
//!
//! {T}, Sacrifice a creature: Destroy target nonblack creature.
// End of the generated card header.
// Phase draft 4548f0b3397b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrongholdAssassin
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice(Filter::Types(Types::CREATURE)),
    ]))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Colors(Colors::BLACK)),
        ]),
    ))
    .effect(&destroy(target()))])
    .card();
