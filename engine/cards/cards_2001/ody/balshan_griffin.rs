// Generated from the card store by `just card header`: notes go below the end marker.
//! Balshan Griffin {3}{U}{U}
//! Creature — Griffin, 3/2
//!
//! Flying
//! {1}{U}, Discard a card: Return this creature to its owner's hand.
// End of the generated card header.
// Provisional (unread 6d1086c3ff84, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BalshanGriffin
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::discard(Filter::Any)]))
            .effect(&return_to_hand(this())),
    ])
    .card();
