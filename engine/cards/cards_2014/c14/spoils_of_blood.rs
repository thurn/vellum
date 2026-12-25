// Generated from the card store by `just card header`: notes go below the end marker.
//! Spoils of Blood {B}
//! Instant
//!
//! Create an X/X black Horror creature token, where X is the number of creatures that died this
//! turn.
// End of the generated card header.
// Provisional (unread 067c548a8cb0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Spoils of Blood
use vellum_card::SizedTokens;
static HORROR: CardDef = Token::HorrorToken
    .abilities(&[Ability::sized_by_x()])
    .card();
static SIZED_HORROR: SizedTokens = SizedTokens {
    player: you(),
    token: &HORROR,
    count: Amount::Fixed(1),
    size: Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
};

pub static CARD: CardDef = Printed::SpoilsOfBlood
    .abilities(&[Ability::spell()
        .where_x()
        .effect(&Effect::CreateSizedTokens(&SIZED_HORROR))])
    .card()
    .creating(&[&HORROR]);
