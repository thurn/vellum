// Generated from the card store by `just card header`: notes go below the end marker.
//! Glittering Wish {G}{W}
//! Sorcery
//!
//! You may reveal a multicolored card you own from outside the game and put it into your hand.
//! Exile Glittering Wish.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlitteringWish
    .abilities(&[Ability::spell().effect(&sequence(&[wish(Filter::Multicolored), exile(this())]))])
    .card();
