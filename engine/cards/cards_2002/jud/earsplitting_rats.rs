// Generated from the card store by `just card header`: notes go below the end marker.
//! Earsplitting Rats {3}{B}
//! Creature — Rat, 2/1
//!
//! When this creature enters, each player discards a card.
//! Discard a card: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 1ba5d9c6273c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EarsplittingRats
    .abilities(&[
        when_enters(&discard(each_player(), 1)),
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)]))
            .effect(&regenerate(this())),
    ])
    .card();
