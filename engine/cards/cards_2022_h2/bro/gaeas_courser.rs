// Generated from the card store by `just card header`: notes go below the end marker.
//! Gaea's Courser {4}{G}
//! Creature — Centaur Soldier, 4/5
//!
//! Whenever this creature attacks, if there are three or more creature cards in your graveyard,
//! draw a card.
// End of the generated card header.
// Provisional (unread 18c25fa4c322, rulings, ui): `just set debt` says what is left to settle.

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
