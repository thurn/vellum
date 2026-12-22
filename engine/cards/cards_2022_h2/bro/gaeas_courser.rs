// Generated from the card store by `just card header`: notes go below the end marker.
//! Gaea's Courser {4}{G}
//! Creature — Centaur Soldier, 4/5
//!
//! Whenever this creature attacks, if there are three or more creature cards in your graveyard,
//! draw a card.
// End of the generated card header.
// Phase draft 18c25fa4c322: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GaeasCourser
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&Condition::Compare(
            Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::CREATURE),
            )),
            Comparison::AtLeast,
            Amount::Fixed(3),
        ))
        .effect(&draw(you(), 1))])
    .card();
