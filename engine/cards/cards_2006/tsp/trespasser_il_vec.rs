// Generated from the card store by `just card header`: notes go below the end marker.
//! Trespasser il-Vec {2}{B}
//! Creature — Human Rogue, 3/1
//!
//! Discard a card: This creature gains shadow until end of turn. (It can block or be blocked by
//! only creatures with shadow.)
// End of the generated card header.
// Phase draft 01c9824a9c73: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrespasserIlVec
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)])).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::SHADOW)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
