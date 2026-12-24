// Generated from the card store by `just card header`: notes go below the end marker.
//! Shapers' Sanctuary {G}
//! Enchantment
//!
//! Whenever a creature you control becomes the target of a spell or ability an opponent controls,
//! you may draw a card.
// End of the generated card header.
// Provisional (unread 4204373782df, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::BecomesTargetOfSpellOrAbility,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
)
.whose(Players::EachOpponent);

pub static CARD: CardDef = Printed::ShapersSanctuary
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&may(you(), &draw(you(), 1)))])
    .card();
