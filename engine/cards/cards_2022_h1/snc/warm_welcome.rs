// Generated from the card store by `just card header`: notes go below the end marker.
//! Warm Welcome {2}{G}
//! Instant
//!
//! Look at the top five cards of your library. You may reveal a creature card from among them and
//! put it into your hand. Put the rest on the bottom of your library in a random order. Create a
//! 1/1 green and white Citizen creature token.
// End of the generated card header.
// Phase draft a7a8d74c9094: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Warm Welcome
static CITIZEN: CardDef = Token::CitizenToken.card();

pub static CARD: CardDef = Printed::WarmWelcome
    .abilities(&[Ability::spell().effect(&sequence(&[
        dig(
            you(),
            5,
            Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::CREATURE))),
            LibraryOrder::Random,
        ),
        create_tokens(you(), &CITIZEN, 1),
    ]))])
    .card()
    .creating(&[&CITIZEN]);
