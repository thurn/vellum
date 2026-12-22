// Generated from the card store by `just card header`: notes go below the end marker.
//! Shroudstomper {3}{W}{W}{B}{B}
//! Creature — Elemental, 5/5
//!
//! Deathtouch
//! Whenever this creature enters or attacks, each opponent loses 2 life. You gain 2 life and draw a
//! card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DRAIN_AND_DRAW: Effect = sequence(&[
    lose_life(each_opponent(), 2),
    gain_life(you(), 2),
    draw(you(), 1),
]);

pub static CARD: CardDef = Printed::Shroudstomper
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        when_enters(&DRAIN_AND_DRAW),
        whenever_attacks(&DRAIN_AND_DRAW).in_paragraph_before(),
    ])
    .card();
