// Generated from the card store by `just card header`: notes go below the end marker.
//! Polluted Bonds {3}{B}{B}
//! Enchantment
//!
//! Whenever a land an opponent controls enters, that player loses 2 life and you gain 2 life.
// End of the generated card header.
// Provisional (unread 1eeafac16b5a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::PollutedBonds
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        lose_life(Players::ControllerOf(that_card()), 2),
        gain_life(you(), 2),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
