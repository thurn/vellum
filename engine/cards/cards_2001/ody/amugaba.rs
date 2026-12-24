// Generated from the card store by `just card header`: notes go below the end marker.
//! Amugaba {5}{U}{U}
//! Creature — Illusion, 6/6
//!
//! Flying
//! {2}{U}, Discard a card: Return this creature to its owner's hand.
// End of the generated card header.
// Provisional (unread 25076fa09e77, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Amugaba
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{U}"), &[CostPart::discard(Filter::Any)]))
            .effect(&return_to_hand(this())),
    ])
    .card();
