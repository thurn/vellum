// Generated from the card store by `just card header`: notes go below the end marker.
//! Spitfire Handler {1}{R}
//! Creature — Goblin, 1/1
//!
//! This creature can't block creatures with power greater than this creature's power.
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpitfireHandler
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlocksOnly {
                blockers: Objects::This,
                attackers: &Filter::NO_STRONGER_THAN_THIS,
            },
            when: When::AsUsual,
        }),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
