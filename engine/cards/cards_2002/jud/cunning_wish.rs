// Generated from the card store by `just card header`: notes go below the end marker.
//! Cunning Wish {2}{U}
//! Instant
//!
//! You may reveal an instant card you own from outside the game and put it into your hand. Exile
//! Cunning Wish.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CunningWish
    .abilities(&[Ability::spell().effect(&sequence(&[
        wish(Filter::Types(Types::INSTANT)),
        exile(this()),
    ]))])
    .card();
