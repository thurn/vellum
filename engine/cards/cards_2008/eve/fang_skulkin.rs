// Generated from the card store by `just card header`: notes go below the end marker.
//! Fang Skulkin {2}
//! Artifact Creature — Scarecrow, 2/1
//!
//! {2}: Target black creature gains wither until end of turn. (It deals damage to creatures in the
//! form of -1/-1 counters.)
// End of the generated card header.
// Phase draft 082a790cc18e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FangSkulkin
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::BLACK),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::WITHER)],
            Duration::EndOfTurn,
        ))])
    .card();
