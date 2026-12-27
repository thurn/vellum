// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindwrack Demon {2}{B}{B}
//! Creature — Demon, 4/5
//!
//! Flying, trample
//! When this creature enters, mill four cards.
//! Delirium — At the beginning of your upkeep, you lose 4 life unless there are four or more card
//! types among cards in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindwrackDemon
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        when_enters(&mill(you(), 4)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&if_then(
            Condition::Not(&Condition::Compare(
                Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(4),
            )),
            &lose_life(you(), 4),
        )),
    ])
    .wordings(&[Wording::of(1).says_you()])
    .flavor_words(&[FlavorWord::new(1, "Delirium")])
    .card();
