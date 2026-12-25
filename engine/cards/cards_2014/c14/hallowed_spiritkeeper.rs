// Generated from the card store by `just card header`: notes go below the end marker.
//! Hallowed Spiritkeeper {1}{W}{W}
//! Creature — Avatar, 3/2
//!
//! Vigilance
//! When this creature dies, create X 1/1 white Spirit creature tokens with flying, where X is the
//! number of creature cards in your graveyard.
// End of the generated card header.
// Provisional (unread 6b9d71b7ef59, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Hallowed Spiritkeeper
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::HallowedSpiritkeeper
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .where_x()
        .effect(&create_tokens_arriving(
            you(),
            &SPIRIT,
            Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::CREATURE),
            )),
            Arrival::NONE,
        ))])
    .card()
    .creating(&[&SPIRIT]);
