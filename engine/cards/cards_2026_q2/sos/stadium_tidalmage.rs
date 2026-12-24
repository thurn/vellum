// Generated from the card store by `just card header`: notes go below the end marker.
//! Stadium Tidalmage {2}{U}{R}
//! Creature — Djinn Sorcerer, 4/4
//!
//! Whenever this creature enters or attacks, you may draw a card. If you do, discard a card.
// End of the generated card header.
// Provisional (unread 306ae870b868, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = may(
    you(),
    &sequence(&[draw(you(), 1), if_then(Condition::Did, &discard(you(), 1))]),
);

pub static CARD: CardDef = Printed::StadiumTidalmage
    .abilities(&[
        when_enters(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before(),
    ])
    .card();
