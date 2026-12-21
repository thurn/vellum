// Generated from the card store by `just card header`: notes go below the end marker.
//! Shell Skulkin {4}
//! Artifact Creature — Scarecrow, 3/2
//!
//! {3}: Target blue creature gains shroud until end of turn. (It can't be the target of spells or
//! abilities.)
// End of the generated card header.
// Phase draft 9e5dd89c504d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShellSkulkin
    .abilities(&[Ability::activated(Cost::mana(mana("{3}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::BLUE)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::SHROUD)],
            Duration::EndOfTurn,
        ))])
    .card();
