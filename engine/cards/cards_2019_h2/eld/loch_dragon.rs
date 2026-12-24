// Generated from the card store by `just card header`: notes go below the end marker.
//! Loch Dragon {U/R}{U/R}{U/R}{U/R}
//! Creature — Dragon, 3/2
//!
//! Flying
//! Whenever this creature enters or attacks, you may discard a card. If you do, draw a card.
// End of the generated card header.
// Provisional (unread 13b8ca05307f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = may(
    you(),
    &sequence(&[discard(you(), 1), if_then(Condition::Did, &draw(you(), 1))]),
);

pub static CARD: CardDef = Printed::LochDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before(),
    ])
    .card();
