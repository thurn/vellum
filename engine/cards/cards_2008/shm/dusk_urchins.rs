// Generated from the card store by `just card header`: notes go below the end marker.
//! Dusk Urchins {2}{B}
//! Creature — Ouphe, 4/3
//!
//! Whenever this creature attacks or blocks, put a -1/-1 counter on it.
//! When this creature dies, draw a card for each -1/-1 counter on it.
// End of the generated card header.
// Provisional (unread 9318ea315084, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = add_counters(this(), CounterKind::MinusOne, 1);

pub static CARD: CardDef = Printed::DuskUrchins
    .abilities(&[
        whenever_attacks(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
        Ability::triggered(&Trigger::DIES).effect(&Effect::Draw {
            player: you(),
            count: Amount::Counters(Objects::This, CounterKind::MinusOne),
        }),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(2).refers(&[(1, Reference::It)]),
    ])
    .card();
