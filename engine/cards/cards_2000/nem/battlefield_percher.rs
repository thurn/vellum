// Generated from the card store by `just card header`: notes go below the end marker.
//! Battlefield Percher {3}{B}{B}
//! Creature — Bird, 2/2
//!
//! Flying
//! This creature can block only creatures with flying.
//! {1}{B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 6e2c27b1820a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattlefieldPercher
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlocksOnly {
                blockers: Objects::This,
                attackers: &Filter::Keywords(Keywords::FLYING),
            },
            when: When::AsUsual,
        }),
        Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
