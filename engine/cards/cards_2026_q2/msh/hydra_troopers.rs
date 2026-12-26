// Generated from the card store by `just card header`: notes go below the end marker.
//! HYDRA Troopers {2}{B}
//! Creature — Human Soldier Villain, 3/2
//!
//! When this creature enters, create a tapped 2/1 black Villain creature token with menace if there
//! are two or more creature cards in your graveyard. Otherwise, mill two cards. (Put the top two
//! cards of your library into your graveyard.)
// End of the generated card header.
// Provisional (unread 4b1f53ebd963, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: HYDRA Troopers
static VILLAIN: CardDef = Token::VillainToken.keywords(Keywords::MENACE).card();

pub static CARD: CardDef = Printed::HydraTroopers
    .abilities(&[when_enters(&if_else(
        Condition::Compare(
            Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::CREATURE),
            )),
            Comparison::AtLeast,
            Amount::Fixed(2),
        ),
        &create_tapped_tokens(you(), &VILLAIN, 1),
        &mill(you(), 2),
    ))])
    .card()
    .creating(&[&VILLAIN]);
