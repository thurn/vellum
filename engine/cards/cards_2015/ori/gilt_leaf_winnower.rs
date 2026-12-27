// Generated from the card store by `just card header`: notes go below the end marker.
//! Gilt-Leaf Winnower {3}{B}{B}
//! Creature — Elf Warrior, 4/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! When this creature enters, you may destroy target non-Elf creature whose power and toughness
//! aren't equal.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiltLeafWinnower
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Elf)),
                Filter::Not(&Filter::stat(
                    Stat::Toughness,
                    Comparison::Equal,
                    StatValue::OwnPower,
                )),
            ]),
        ))
        .effect(&may(you(), &destroy(target())))])
    .card();
