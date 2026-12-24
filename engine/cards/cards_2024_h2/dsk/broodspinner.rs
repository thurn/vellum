// Generated from the card store by `just card header`: notes go below the end marker.
//! Broodspinner {B}{G}
//! Creature — Spider, 2/3
//!
//! Reach
//! When this creature enters, surveil 2. (Look at the top two cards of your library, then put any
//! number of them into your graveyard and the rest on top of your library in any order.)
//! {4}{B}{G}, {T}, Sacrifice this creature: Create a number of 1/1 black and green Insect creature
//! tokens with flying equal to the number of card types among cards in your graveyard.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Broodspinner
static INSECT: CardDef = Token::InsectTokenBg.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::Broodspinner
    .keywords(Keywords::REACH)
    .abilities(&[
        when_enters(&surveil(you(), 2)),
        Ability::activated(Cost::of(
            mana("{4}{B}{G}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&create_tokens_arriving(
            you(),
            &INSECT,
            Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
            Arrival::NONE,
        )),
    ])
    .card()
    .creating(&[&INSECT]);
