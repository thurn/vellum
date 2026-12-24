// Generated from the card store by `just card header`: notes go below the end marker.
//! Peace of Mind {1}{W}
//! Enchantment
//!
//! {W}, Discard a card: You gain 3 life.
// End of the generated card header.
// Provisional (unread 7f8fadc46631, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PeaceOfMind
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::discard(Filter::Any)]))
            .effect(&gain_life(you(), 3)),
    ])
    .card();
