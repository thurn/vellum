// Generated from the card store by `just card header`: notes go below the end marker.
//! Slitherwisp {U}{B}{B}
//! Creature — Elemental Nightmare, 3/2
//!
//! Flash
//! Whenever you cast another spell that has flash, you draw a card and each opponent loses 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ANOTHER_FLASH_SPELL: Trigger = Trigger::of(
    TriggerEvent::Casts,
    vellum_card::Subject::Another(Filter::Keywords(Keywords::FLASH)),
)
.whose(Players::You);

pub static CARD: CardDef = Printed::Slitherwisp
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&ANOTHER_FLASH_SPELL).effect(&sequence(&[
            draw(you(), 1),
            lose_life(each_opponent(), 1),
        ])),
    ])
    .card();
