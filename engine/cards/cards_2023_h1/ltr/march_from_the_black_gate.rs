// Generated from the card store by `just card header`: notes go below the end marker.
//! March from the Black Gate {1}{B}
//! Enchantment
//!
//! When this enchantment enters and whenever an Army you control attacks, amass Orcs 1. (Put a
//! +1/+1 counter on an Army you control. It's also an Orc. If you don't control an Army, create a
//! 0/0 black Orc Army creature token first.)
// End of the generated card header.
// Provisional (unread b8ecb33e6b6c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const EVENT_TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Army),
        Filter::Whose(&Players::You),
    ])),
);
const EVENT_TRIGGER_1: Trigger = Trigger::ENTERS.also(&EVENT_TRIGGER_0);

pub static CARD: CardDef = Printed::MarchFromTheBlackGate
    .abilities(&[Ability::triggered(&EVENT_TRIGGER_1).effect(&amass(crate::tokens::ORCS, 1))])
    .card()
    .creating(&[&crate::tokens::ORC_ARMY]);
