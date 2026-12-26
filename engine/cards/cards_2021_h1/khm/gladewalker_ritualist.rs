// Generated from the card store by `just card header`: notes go below the end marker.
//! Gladewalker Ritualist {2}{G}
//! Creature — Shapeshifter, 3/3
//!
//! Changeling (This card is every creature type.)
//! Whenever another creature you control named Gladewalker Ritualist enters, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GladewalkerRitualist
    .keywords(Keywords::CHANGELING)
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        vellum_card::Subject::Another(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Named("Gladewalker Ritualist"),
            Filter::Whose(&Players::You),
        ])),
    ))
    .effect(&draw(you(), 1))])
    .card();
