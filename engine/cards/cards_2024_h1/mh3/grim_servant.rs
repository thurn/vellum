// Generated from the card store by `just card header`: notes go below the end marker.
//! Grim Servant {3}{B}
//! Creature — Zombie Warlock, 3/2
//!
//! Menace
//! When this creature enters, search your library for a card with mana value less than or equal to
//! your devotion to black, reveal it, put it into your hand, then shuffle. You lose 3 life. (Each
//! {B} in the mana costs of permanents you control counts toward your devotion to black.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrimServant
    .keywords(Keywords::MENACE)
    .abilities(&[when_enters(&sequence(&[
        search(
            you(),
            Filter::stat(
                Stat::ManaValue,
                Comparison::AtMost,
                StatValue::Amount(&Amount::Devotion {
                    players: Players::You,
                    colors: Colors::BLACK,
                }),
            ),
            Found::RevealToHand,
        ),
        lose_life(you(), 3),
    ]))])
    .card();
