// Generated from the card store by `just card header`: notes go below the end marker.
//! Wicker Warcrawler {5}
//! Artifact Creature — Scarecrow, 6/6
//!
//! Whenever this creature attacks or blocks, put a -1/-1 counter on it at end of combat.
// End of the generated card header.
// Provisional (unread 1914ac40ff0b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = delay(2);

pub static CARD: CardDef = Printed::WickerWarcrawler
    .abilities(&[
        whenever_attacks(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&add_counters(this(), CounterKind::MinusOne, 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
