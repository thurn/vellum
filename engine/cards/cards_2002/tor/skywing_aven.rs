// Generated from the card store by `just card header`: notes go below the end marker.
//! Skywing Aven {2}{U}
//! Creature — Bird Soldier, 2/1
//!
//! Flying
//! Discard a card: Return this creature to its owner's hand.
// End of the generated card header.
// Provisional (unread 34b222e2f802, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkywingAven
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)]))
            .effect(&return_to_hand(this())),
    ])
    .card();
