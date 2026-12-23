// Generated from the card store by `just card header`: notes go below the end marker.
//! Skywing Aven {2}{U}
//! Creature — Bird Soldier, 2/1
//!
//! Flying
//! Discard a card: Return this creature to its owner's hand.
// End of the generated card header.
// Phase draft 34b222e2f802: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkywingAven
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)]))
            .effect(&return_to_hand(this())),
    ])
    .card();
