// Generated from the card store by `just card header`: notes go below the end marker.
//! Burning Inquiry {R}
//! Sorcery
//!
//! Each player draws three cards, then discards three cards at random.
// End of the generated card header.
// Provisional (unread 04830acb414f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurningInquiry
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(each_player(), 3),
        discard_at_random(each_player(), Amount::Fixed(3)),
    ]))])
    .card();
