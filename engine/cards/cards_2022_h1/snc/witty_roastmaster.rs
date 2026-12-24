// Generated from the card store by `just card header`: notes go below the end marker.
//! Witty Roastmaster {2}{R}
//! Creature — Devil Citizen, 3/2
//!
//! Alliance — Whenever another creature you control enters, this creature deals 1 damage to each
//! opponent.
// End of the generated card header.
// Provisional (unread c1abcad3b2e0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::WittyRoastmaster
    .abilities(
        &[Ability::triggered(&TRIGGER_0).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        })],
    )
    .flavor_words(&[FlavorWord::new(0, "Alliance")])
    .card();
