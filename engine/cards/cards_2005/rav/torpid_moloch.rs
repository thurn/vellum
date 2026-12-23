// Generated from the card store by `just card header`: notes go below the end marker.
//! Torpid Moloch {R}
//! Creature — Lizard, 3/2
//!
//! Defender (This creature can't attack.)
//! Sacrifice three lands: This creature loses defender until end of turn.
// End of the generated card header.
// Phase draft 3cf39d46d48d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TorpidMoloch
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::sacrifice_n(
        Filter::Types(Types::LAND),
        3,
    )]))
    .effect(&modify(
        this(),
        &[Modification::LoseKeywords(Keywords::DEFENDER)],
        Duration::EndOfTurn,
    ))])
    .card();
