// Generated from the card store by `just card header`: notes go below the end marker.
//! Vinereap Mentor {B}{G}
//! Creature — Squirrel Druid, 3/2
//!
//! When this creature enters or dies, create a Food token. (It's an artifact with "{2}, {T},
//! Sacrifice this token: You gain 3 life.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

static A_FOOD: Effect = create_tokens(you(), &FOOD, 1);

pub static CARD: CardDef = Printed::VinereapMentor
    .abilities(&[
        when_enters(&A_FOOD),
        Ability::triggered(&Trigger::DIES)
            .effect(&A_FOOD)
            .in_paragraph_before(),
    ])
    .card()
    .creating(&[&FOOD]);
