// Generated from the card store by `just card header`: notes go below the end marker.
//! Qal Sisma Behemoth {2}{R}
//! Creature — Ogre Warrior, 5/5
//!
//! This creature can't attack or block unless you pay {2}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QalSismaBehemoth
    .abilities(&[Ability::rule_change(
        &const {
            RuleChange {
                players: Players::You,
                when: When::AsUsual,
                what: Governed::CombatCostOn(Objects::This, ManaCost::generic(2)),
            }
        },
    )])
    .card();
