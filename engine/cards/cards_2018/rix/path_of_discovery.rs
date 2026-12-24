// Generated from the card store by `just card header`: notes go below the end marker.
//! Path of Discovery {3}{G}
//! Enchantment
//!
//! Whenever a creature you control enters, it explores. (Reveal the top card of your library. Put
//! that card into your hand if it's a land. Otherwise, put a +1/+1 counter on the creature, then
//! put the card back or put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 0ef91d02510c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::PathOfDiscovery
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&explore(that_card()))])
    .card();
