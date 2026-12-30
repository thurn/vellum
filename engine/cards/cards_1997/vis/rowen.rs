// Generated from the card store by `just card header`: notes go below the end marker.
//! Rowen {2}{G}{G}
//! Enchantment
//!
//! Reveal the first card you draw each turn. Whenever you reveal a basic land card this way, draw a
//! card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::Subject;

const REVEALED_BASIC_LAND: Trigger = Trigger::of(
    TriggerEvent::RevealFirstDrawEachTurn,
    Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Supertypes(Supertypes::BASIC),
    ])),
);

pub static CARD: CardDef = Printed::Rowen
    .abilities(&[Ability::triggered(&REVEALED_BASIC_LAND).effect(&draw(you(), 1))])
    .card();
