// Generated from the card store by `just card header`: notes go below the end marker.
//! Battlewise Hoplite {W}{U}
//! Creature — Human Soldier, 2/2
//!
//! Heroic — Whenever you cast a spell that targets this creature, put a +1/+1 counter on this
//! creature, then scry 1. (To scry 1, look at the top card of your library, then you may put that
//! card on the bottom.)
// End of the generated card header.
// Provisional (unread 86b377fe0226, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattlewiseHoplite
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .effect(&sequence(&[
                add_counters(this(), CounterKind::PlusOne, 1),
                scry(you(), 1),
            ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::Name)])])
    .card();
