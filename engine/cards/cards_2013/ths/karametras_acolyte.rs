// Generated from the card store by `just card header`: notes go below the end marker.
//! Karametra's Acolyte {3}{G}
//! Creature — Human Druid, 1/4
//!
//! {T}: Add an amount of {G} equal to your devotion to green. (Each {G} in the mana costs of
//! permanents you control counts toward your devotion to green.)
// End of the generated card header.
// Provisional (unread 0b76b8d66c3e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KarametrasAcolyte
    .abilities(&[Ability::mana_of(
        Cost::TAP,
        &[Term::counted(
            ManaColor::Green,
            Amount::Devotion {
                players: Players::You,
                colors: Colors::GREEN,
            },
        )],
    )])
    .card();
