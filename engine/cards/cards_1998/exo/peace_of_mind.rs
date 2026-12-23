// Generated from the card store by `just card header`: notes go below the end marker.
//! Peace of Mind {1}{W}
//! Enchantment
//!
//! {W}, Discard a card: You gain 3 life.
// End of the generated card header.
// Phase draft 7f8fadc46631: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PeaceOfMind
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::discard(Filter::Any)]))
            .effect(&gain_life(you(), 3)),
    ])
    .card();
