// Generated from the card store by `just card header`: notes go below the end marker.
//! Evangel of Heliod {4}{W}{W}
//! Creature — Human Cleric, 1/3
//!
//! When this creature enters, create a number of 1/1 white Soldier creature tokens equal to your
//! devotion to white. (Each {W} in the mana costs of permanents you control counts toward your
//! devotion to white.)
// End of the generated card header.
// Provisional (unread cae98a31ab36, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Evangel of Heliod
static SOLDIER: CardDef = Token::SoldierTokenW.card();

pub static CARD: CardDef = Printed::EvangelOfHeliod
    .abilities(&[when_enters(&create_tokens_arriving(
        you(),
        &SOLDIER,
        Amount::Devotion {
            players: Players::You,
            colors: Colors::WHITE,
        },
        Arrival::NONE,
    ))])
    .card()
    .creating(&[&SOLDIER]);
