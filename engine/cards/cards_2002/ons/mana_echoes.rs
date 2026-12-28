// Generated from the card store by `just card header`: notes go below the end marker.
//! Mana Echoes {2}{R}{R}
//! Enchantment
//!
//! Whenever a creature enters, you may add an amount of {C} equal to the number of creatures you
//! control that share a creature type with it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const KIN: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::SharesCreatureTypeWithObjects(&Objects::TriggeredOn),
]));

pub static CARD: CardDef = Printed::ManaEchoes
    .abilities(&[Ability::triggered(&Trigger::of(
        vellum_card::TriggerEvent::Enters,
        vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
    ))
    .effect(&may(
        you(),
        &add_mana_of_kind(you(), ManaColor::Colorless, Amount::Count(&KIN)),
    ))])
    .card();
