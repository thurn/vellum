// Generated from the card store by `just card header`: notes go below the end marker.
//! Extravagant Spirit {3}{U}
//! Creature — Spirit, 4/4
//!
//! Flying
//! At the beginning of your upkeep, sacrifice this creature unless you pay {1} for each card in
//! your hand.
// End of the generated card header.
// Provisional (unread 42a6f80fdd2d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExtravagantSpirit
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&unless(
            &sacrifice(this()),
            you(),
            Cost::part(&CostPart::GenericFor(&Amount::Count(&cards_in(
                Zone::Hand,
                &Players::You,
                Filter::Any,
            )))),
        )),
    ])
    .card();
