// Generated from the card store by `just card header`: notes go below the end marker.
//! Pixie Queen {2}{G}{G}
//! Creature — Faerie, 1/1
//!
//! Flying
//! {G}{G}{G}, {T}: Target creature gains flying until end of turn.
// End of the generated card header.
// Phase draft dec5a2e45f36: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PixieQueen
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}{G}{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
