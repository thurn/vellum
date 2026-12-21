// Generated from the card store by `just card header`: notes go below the end marker.
//! Ecstatic Electromancer {1}{U/R}{U/R}
//! Creature — Goblin Wizard, 2/3
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! Whenever this creature enters or attacks, you may discard a card. If you do, draw a card.
// End of the generated card header.
// Phase draft 38476f9974af: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = may(
    you(),
    &sequence(&[discard(you(), 1), if_then(Condition::Did, &draw(you(), 1))]),
);

pub static CARD: CardDef = Printed::EcstaticElectromancer
    .abilities(&[
        Ability::prowess(),
        when_enters(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before(),
    ])
    .card();
