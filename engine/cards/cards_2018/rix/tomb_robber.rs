// Generated from the card store by `just card header`: notes go below the end marker.
//! Tomb Robber {2}{B}
//! Creature — Human Pirate, 1/1
//!
//! Menace
//! {1}, Discard a card: This creature explores. (Reveal the top card of your library. Put that card
//! into your hand if it's a land. Otherwise, put a +1/+1 counter on this creature, then put the
//! card back or put it into your graveyard.)
// End of the generated card header.
// Provisional (unread fccb8ef823c0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TombRobber
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::discard(Filter::Any)]))
            .effect(&explore(this())),
    ])
    .card();
