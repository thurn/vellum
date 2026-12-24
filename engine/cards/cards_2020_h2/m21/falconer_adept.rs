// Generated from the card store by `just card header`: notes go below the end marker.
//! Falconer Adept {3}{W}
//! Creature — Human Soldier, 2/3
//!
//! Whenever this creature attacks, create a 1/1 white Bird creature token with flying that's tapped
//! and attacking.
// End of the generated card header.
// Provisional (unread 213118543991, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Falconer Adept
static BIRD: CardDef = Token::BirdToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::FalconerAdept
    .abilities(&[whenever_attacks(&create_attacking_tokens(
        you(),
        &BIRD,
        1,
        each_opponent(),
    ))])
    .card()
    .creating(&[&BIRD]);
