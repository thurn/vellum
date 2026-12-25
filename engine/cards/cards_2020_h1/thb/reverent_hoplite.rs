// Generated from the card store by `just card header`: notes go below the end marker.
//! Reverent Hoplite {4}{W}
//! Creature — Human Soldier, 1/2
//!
//! When this creature enters, create a number of 1/1 white Human Soldier creature tokens equal to
//! your devotion to white. (Each {W} in the mana costs of permanents you control counts toward your
//! devotion to white.)
// End of the generated card header.
// Provisional (unread 0f673a811676, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Reverent Hoplite
static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

pub static CARD: CardDef = Printed::ReverentHoplite
    .abilities(&[when_enters(&create_tokens_arriving(
        you(),
        &HUMAN_SOLDIER,
        Amount::Devotion {
            players: Players::You,
            colors: Colors::WHITE,
        },
        Arrival::NONE,
    ))])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
