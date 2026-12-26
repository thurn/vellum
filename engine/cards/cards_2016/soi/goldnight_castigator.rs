// Generated from the card store by `just card header`: notes go below the end marker.
//! Goldnight Castigator {2}{R}{R}
//! Creature — Angel, 4/9
//!
//! Flying, haste
//! If a source would deal damage to you, it deals double that damage to you instead.
//! If a source would deal damage to this creature, it deals double that damage to this creature
//! instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoldnightCastigator
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::replacing(&damage_times(
            &DamageMatch {
                to: Some(Recipients::Players(Players::You)),
                ..DamageMatch::ANY
            },
            2,
        )),
        Ability::replacing(&damage_times(
            &DamageMatch {
                to: Some(Recipients::Permanents(this())),
                ..DamageMatch::ANY
            },
            2,
        )),
    ])
    .card();
