// Generated from the card store by `just card header`: notes go below the end marker.
//! Underworld Hermit {4}{B}{B}
//! Creature — Human Peasant, 3/3
//!
//! When this creature enters, create a number of 1/1 green Squirrel creature tokens equal to your
//! devotion to black. (Each {B} in the mana costs of permanents you control counts toward your
//! devotion to black.)
// End of the generated card header.
// Provisional (unread b7ba1d145250, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Underworld Hermit
static SQUIRREL: CardDef = Token::SquirrelToken.card();

pub static CARD: CardDef = Printed::UnderworldHermit
    .abilities(&[when_enters(&create_tokens_arriving(
        you(),
        &SQUIRREL,
        Amount::Devotion {
            players: Players::You,
            colors: Colors::BLACK,
        },
        Arrival::NONE,
    ))])
    .card()
    .creating(&[&SQUIRREL]);
