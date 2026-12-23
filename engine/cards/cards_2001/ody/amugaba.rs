// Generated from the card store by `just card header`: notes go below the end marker.
//! Amugaba {5}{U}{U}
//! Creature — Illusion, 6/6
//!
//! Flying
//! {2}{U}, Discard a card: Return this creature to its owner's hand.
// End of the generated card header.
// Phase draft 25076fa09e77: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Amugaba
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{U}"), &[CostPart::discard(Filter::Any)]))
            .effect(&return_to_hand(this())),
    ])
    .card();
