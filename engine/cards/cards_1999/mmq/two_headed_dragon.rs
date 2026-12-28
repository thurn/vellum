// Generated from the card store by `just card header`: notes go below the end marker.
//! Two-Headed Dragon {4}{R}{R}
//! Creature — Dragon, 4/4
//!
//! Flying
//! Menace (This creature can't be blocked except by two or more creatures.)
//! This creature can block an additional creature each combat.
//! {1}{R}: This creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TwoHeadedDragon
    .keywords(Keywords::FLYING.union(Keywords::MENACE))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlockAdditional(Objects::This, 1),
            when: When::AsUsual,
        }),
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
