// Generated from the card store by `just card header`: notes go below the end marker.
//! Lictor {3}{G}
//! Creature — Tyranid, 3/3
//!
//! Flash
//! Pheromone Trail — When this creature enters, if a creature entered the battlefield under an
//! opponent's control this turn, create a 3/3 green Tyranid Warrior creature token with trample.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Lictor
static TYRANID_WARRIOR: CardDef = Token::TyranidWarriorToken
    .keywords(Keywords::TRAMPLE)
    .card();

pub static CARD: CardDef = Printed::Lictor
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Most(
                Players::EachOpponent,
                &Amount::Tally(Players::You, Tally::CreaturesEntered, Span::ThisTurn),
            ),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&create_tokens(you(), &TYRANID_WARRIOR, 1))])
    .flavor_words(&[FlavorWord::new(0, "Pheromone Trail")])
    .card()
    .creating(&[&TYRANID_WARRIOR]);
