// Generated from the card store by `just card header`: notes go below the end marker.
//! Carrion Call {3}{G}
//! Instant
//!
//! Create two 1/1 green Phyrexian Insect creature tokens with infect. (They deal damage to
//! creatures in the form of -1/-1 counters and to players in the form of poison counters.)
// End of the generated card header.
// Provisional (unread bc2cdffd3c67, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Carrion Call
static PHYREXIAN_INSECT: CardDef = Token::PhyrexianInsectToken
    .keywords(Keywords::INFECT)
    .card();

pub static CARD: CardDef = Printed::CarrionCall
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &PHYREXIAN_INSECT, 2))])
    .card()
    .creating(&[&PHYREXIAN_INSECT]);
