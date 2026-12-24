// Generated from the card store by `just card header`: notes go below the end marker.
//! Gargoyle Flock {2}{G}{U}
//! Creature — Tyranid Gargoyle, 2/2
//!
//! Flying
//! Skyswarm — At the beginning of your end step, if a creature entered the battlefield under your
//! control this turn, create a 1/1 blue Tyranid Gargoyle creature token with flying.
// End of the generated card header.
// Provisional (unread 5a1eb11a7830, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Gargoyle Flock
static TYRANID_GARGOYLE: CardDef = Token::TyranidGargoyleToken
    .keywords(Keywords::FLYING)
    .card();

pub static CARD: CardDef = Printed::GargoyleFlock
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::CreaturesEntered, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&create_tokens(you(), &TYRANID_GARGOYLE, 1)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Skyswarm")])
    .card()
    .creating(&[&TYRANID_GARGOYLE]);
