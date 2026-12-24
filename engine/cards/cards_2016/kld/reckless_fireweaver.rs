// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless Fireweaver {1}{R}
//! Creature — Human Artificer, 1/3
//!
//! Whenever an artifact you control enters, this creature deals 1 damage to each opponent.
// End of the generated card header.
// Provisional (unread 836f26f4dc52, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::RecklessFireweaver
    .abilities(
        &[Ability::triggered(&TRIGGER_0).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        })],
    )
    .card();
