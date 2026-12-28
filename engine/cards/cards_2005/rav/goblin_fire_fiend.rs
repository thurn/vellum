// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Fire Fiend {3}{R}
//! Creature — Goblin Berserker, 1/1
//!
//! Haste
//! This creature must be blocked if able.
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinFireFiend
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustBeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
