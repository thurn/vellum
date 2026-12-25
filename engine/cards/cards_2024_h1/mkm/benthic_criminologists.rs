// Generated from the card store by `just card header`: notes go below the end marker.
//! Benthic Criminologists {4}{U}
//! Creature — Merfolk Wizard, 4/5
//!
//! Whenever this creature enters or attacks, you may sacrifice an artifact. If you do, draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = may(
    you(),
    &sequence(&[
        sacrifice_chosen(you(), Filter::Types(Types::ARTIFACT), 1),
        if_then(Condition::Did, &draw(you(), 1)),
    ]),
);

pub static CARD: CardDef = Printed::BenthicCriminologists
    .abilities(&[
        when_enters(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before(),
    ])
    .card();
