// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless Amplimancer {1}{G}
//! Creature — Elf Druid, 2/2
//!
//! {4}{G}: Double this creature's power and toughness until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RecklessAmplimancer
    .abilities(&[
        Ability::activated(Cost::mana(mana("{4}{G}"))).effect(&modify(
            this(),
            &[Modification::MultiplyPt {
                factor: 2,
                power: true,
                toughness: true,
            }],
            Duration::EndOfTurn,
        )),
    ])
    .card();
