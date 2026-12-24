// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Chorus {3}{W}{W}
//! Enchantment
//!
//! Whenever a creature you control enters, you gain life equal to its toughness.
// End of the generated card header.
// Provisional (unread 25b4aff4a7cc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::AngelicChorus
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&Effect::GainLife {
        player: you(),
        amount: Amount::Toughness(Objects::TriggeredOn),
    })])
    .card();
