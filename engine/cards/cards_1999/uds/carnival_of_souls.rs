// Generated from the card store by `just card header`: notes go below the end marker.
//! Carnival of Souls {1}{B}
//! Enchantment
//!
//! Whenever a creature enters, you lose 1 life and add {B}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
);

pub static CARD: CardDef = Printed::CarnivalOfSouls
    .abilities(&[Ability::triggered(&CREATURE_ENTERS).effect(&sequence(&[
        lose_life(you(), 1),
        add_mana_of_kind(you(), ManaColor::Black, Amount::Fixed(1)),
    ]))])
    .card();
