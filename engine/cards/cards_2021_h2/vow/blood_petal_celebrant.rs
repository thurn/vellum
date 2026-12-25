// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Petal Celebrant {1}{R}
//! Creature — Vampire, 2/1
//!
//! This creature has first strike as long as it's attacking.
//! When this creature dies, create a Blood token. (It's an artifact with "{1}, {T}, Discard a card,
//! Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (unread e66a52e75f27, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::BLOOD;

pub static CARD: CardDef = Printed::BloodPetalCelebrant
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Is(this(), Filter::Attacking)),
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
        Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &BLOOD, 1)),
    ])
    .card()
    .creating(&[&BLOOD]);
