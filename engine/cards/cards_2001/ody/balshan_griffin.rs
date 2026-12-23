// Generated from the card store by `just card header`: notes go below the end marker.
//! Balshan Griffin {3}{U}{U}
//! Creature — Griffin, 3/2
//!
//! Flying
//! {1}{U}, Discard a card: Return this creature to its owner's hand.
// End of the generated card header.
// Phase draft 6d1086c3ff84: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BalshanGriffin
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::discard(Filter::Any)]))
            .effect(&return_to_hand(this())),
    ])
    .card();
