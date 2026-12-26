// Generated from the card store by `just card header`: notes go below the end marker.
//! Fresh Meat {3}{G}
//! Instant
//!
//! Create a 3/3 green Beast creature token for each creature put into your graveyard from the
//! battlefield this turn.
// End of the generated card header.
// Provisional (unread 0e9ad0c22357, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Fresh Meat
static BEAST: CardDef = Token::BeastToken.card();

pub static CARD: CardDef = Printed::FreshMeat
    .abilities(&[Ability::spell().effect(&create_tokens_arriving(
        you(),
        &BEAST,
        Amount::Tally(
            Players::You,
            Tally::ZoneMoves(ZoneMoves::put_into_graveyard(
                &Filter::Types(Types::CREATURE),
                Some(Zone::Battlefield),
            )),
            Span::ThisTurn,
        ),
        Arrival::NONE,
    ))])
    .card()
    .creating(&[&BEAST]);
