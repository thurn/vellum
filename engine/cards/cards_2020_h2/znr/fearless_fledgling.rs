// Generated from the card store by `just card header`: notes go below the end marker.
//! Fearless Fledgling {1}{W}
//! Creature — Griffin, 1/1
//!
//! Landfall — Whenever a land you control enters, put a +1/+1 counter on this creature. It gains
//! flying until end of turn.
// End of the generated card header.
// Provisional (unread 1875176a47ca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::FearlessFledgling
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
