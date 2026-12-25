// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanguimancy {4}{B}
//! Sorcery
//!
//! You draw X cards and you lose X life, where X is your devotion to black. (Each {B} in the mana
//! costs of permanents you control counts toward your devotion to black.)
// End of the generated card header.
// Provisional (unread 5713ca76836a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sanguimancy
    .abilities(&[Ability::spell().where_x().effect(&sequence(&[
        Effect::Draw {
            player: you(),
            count: Amount::Devotion {
                players: Players::You,
                colors: Colors::BLACK,
            },
        },
        Effect::LoseLife {
            player: you(),
            amount: Amount::Devotion {
                players: Players::You,
                colors: Colors::BLACK,
            },
        },
    ]))])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card();
