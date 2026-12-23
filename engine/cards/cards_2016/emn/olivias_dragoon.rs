// Generated from the card store by `just card header`: notes go below the end marker.
//! Olivia's Dragoon {1}{B}
//! Creature — Vampire Berserker, 2/2
//!
//! Discard a card: This creature gains flying until end of turn.
// End of the generated card header.
// Phase draft 590d5ff3d5be: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OliviasDragoon
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)])).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
