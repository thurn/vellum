// Generated from the card store by `just card header`: notes go below the end marker.
//! Tunneling Geopede {2}{R}
//! Creature — Insect, 3/2
//!
//! Landfall — Whenever a land you control enters, this creature deals 1 damage to each opponent.
// End of the generated card header.
// Provisional (unread 448e52708464, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TunnelingGeopede
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        })])
    .card();
