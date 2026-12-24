// Generated from the card store by `just card header`: notes go below the end marker.
//! Lifecrafter's Bestiary {3}
//! Artifact
//!
//! At the beginning of your upkeep, scry 1.
//! Whenever you cast a creature spell, you may pay {G}. If you do, draw a card.
// End of the generated card header.
// Provisional (unread c937513b5147, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LifecraftersBestiary
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&scry(you(), 1)),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            may_pay(you(), mana("{G}")),
            if_then(if_you_do(), &draw(you(), 1)),
        ])),
    ])
    .card();
