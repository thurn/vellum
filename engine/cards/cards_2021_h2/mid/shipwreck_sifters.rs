// Generated from the card store by `just card header`: notes go below the end marker.
//! Shipwreck Sifters {1}{U}
//! Creature — Spirit, 1/2
//!
//! When this creature enters, draw a card, then discard a card.
//! Whenever you discard a Spirit card or a card with disturb, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SPIRIT_OR_DISTURB_DISCARDED: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Discards,
    vellum_card::Subject::A(Filter::AnyOf(&[
        Filter::Subtype(Subtype::Spirit),
        Filter::HasDisturb,
    ])),
)
.whose(Players::You);

pub static CARD: CardDef = Printed::ShipwreckSifters
    .abilities(&[
        when_enters(&sequence(&[draw(you(), 1), discard(you(), 1)])),
        Ability::triggered(&SPIRIT_OR_DISTURB_DISCARDED).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
