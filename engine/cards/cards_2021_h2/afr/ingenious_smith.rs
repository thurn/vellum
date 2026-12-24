// Generated from the card store by `just card header`: notes go below the end marker.
//! Ingenious Smith {1}{W}
//! Creature — Human Artificer, 1/1
//!
//! When this creature enters, look at the top four cards of your library. You may reveal an
//! artifact card from among them and put it into your hand. Put the rest on the bottom of your
//! library in a random order.
//! Whenever one or more artifacts you control enter, put a +1/+1 counter on this creature. This
//! ability triggers only once each turn.
// End of the generated card header.
// Provisional (unread 3b3ae6d3adfb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
)
.batched();

pub static CARD: CardDef = Printed::IngeniousSmith
    .abilities(&[
        when_enters(&dig(
            you(),
            4,
            Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::ARTIFACT))),
            LibraryOrder::Random,
        )),
        Ability::triggered(&TRIGGER_0)
            .triggers_once_each_turn()
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
