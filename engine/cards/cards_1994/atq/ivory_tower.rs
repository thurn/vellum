// Generated from the card store by `just card header`: notes go below the end marker.
//! Ivory Tower {1}
//! Artifact
//!
//! At the beginning of your upkeep, you gain X life, where X is the number of cards in your hand
//! minus 4.
// End of the generated card header.
// Provisional (unread d1d59a6a4629, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IvoryTower
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .where_x()
            .effect(&Effect::GainLife {
                player: you(),
                amount: Amount::Difference(
                    &Amount::Count(&hand_of(&Players::You)),
                    &Amount::Fixed(4),
                ),
            }),
    ])
    .card();
