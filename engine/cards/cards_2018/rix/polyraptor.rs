// Generated from the card store by `just card header`: notes go below the end marker.
//! Polyraptor {6}{G}{G}
//! Creature — Dinosaur, 5/5
//!
//! Enrage — Whenever this creature is dealt damage, create a token that's a copy of this creature.
// End of the generated card header.
// Provisional (unread ab84a00773fa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Polyraptor
    .abilities(&[Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
        .enrage()
        .effect(&create_copy(you(), this()))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
