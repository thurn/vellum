// Generated from the card store by `just card header`: notes go below the end marker.
//! Agent Maria Hill {W}
//! Legendary Creature — Human Spy Hero, 2/1
//!
//! Whenever Agent Maria Hill becomes tapped to pay a teamwork cost, put a +1/+1 counter on her and
//! draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AgentMariaHill
    .abilities(&[
        Ability::triggered(&Trigger::tapped_for_teamwork(vellum_card::Subject::This)).effect(
            &sequence(&[
                add_counters(this(), CounterKind::PlusOne, 1),
                draw(you(), 1),
            ]),
        ),
    ])
    .card();
