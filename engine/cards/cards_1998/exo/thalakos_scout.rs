// Generated from the card store by `just card header`: notes go below the end marker.
//! Thalakos Scout {2}{U}
//! Creature — Thalakos Soldier Scout, 2/1
//!
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! Discard a card: Return this creature to its owner's hand.
// End of the generated card header.
// Phase draft c21278ead825: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThalakosScout
    .keywords(Keywords::SHADOW)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)]))
            .effect(&return_to_hand(this())),
    ])
    .card();
