// Generated from the card store by `just card header`: notes go below the end marker.
//! Beast Whisperer {2}{G}{G}
//! Creature — Elf Druid, 2/3
//!
//! Whenever you cast a creature spell, draw a card.
// End of the generated card header.
// Provisional (unread 0f3e97ea608c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeastWhisperer
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::CREATURE),
    ))
    .effect(&draw(you(), 1))])
    .card();
