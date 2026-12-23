// Generated from the card store by `just card header`: notes go below the end marker.
//! Marsh Lurker {3}{B}
//! Creature — Beast, 3/2
//!
//! Sacrifice a Swamp: This creature gains fear until end of turn. (It can't be blocked except by
//! artifact creatures and/or black creatures.)
// End of the generated card header.
// Phase draft 62c577a536b1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarshLurker
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Swamp,
        ))]))
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FEAR)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
