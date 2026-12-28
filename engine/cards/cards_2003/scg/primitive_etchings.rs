// Generated from the card store by `just card header`: notes go below the end marker.
//! Primitive Etchings {2}{G}{G}
//! Enchantment
//!
//! Reveal the first card you draw each turn. Whenever you reveal a creature card this way, draw a
//! card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::Subject;

/// "Whenever you reveal a creature card this way", of the first card drawn each turn.
const REVEALED_CREATURE: Trigger = Trigger::of(
    TriggerEvent::RevealFirstDrawEachTurn,
    Subject::A(creature()),
);

pub static CARD: CardDef = Printed::PrimitiveEtchings
    .abilities(&[Ability::triggered(&REVEALED_CREATURE).effect(&draw(you(), 1))])
    .card();
