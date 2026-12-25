// Generated from the card store by `just card header`: notes go below the end marker.
//! Manic Scribe {1}{U}
//! Creature — Human Wizard, 0/3
//!
//! When this creature enters, each opponent mills three cards.
//! Delirium — At the beginning of each opponent's upkeep, if there are four or more card types
//! among cards in your graveyard, that player mills three cards.
// End of the generated card header.
// Provisional (unread 68a82f3dd1f7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManicScribe
    .abilities(&[
        when_enters(&mill(each_opponent(), 3)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachOpponent))
            .only_if(&Condition::Compare(
                Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ))
            .effect(&mill(that_player(), 3)),
    ])
    .flavor_words(&[FlavorWord::new(1, "Delirium")])
    .card();
