// Generated from the card store by `just card header`: notes go below the end marker.
//! Patrol Hound {1}{W}
//! Creature — Dog, 2/2
//!
//! Discard a card: This creature gains first strike until end of turn.
// End of the generated card header.
// Phase draft 5f4036900fac: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PatrolHound
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)])).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
