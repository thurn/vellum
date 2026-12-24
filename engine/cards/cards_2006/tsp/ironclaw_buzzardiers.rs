// Generated from the card store by `just card header`: notes go below the end marker.
//! Ironclaw Buzzardiers {2}{R}
//! Creature — Orc Scout, 2/2
//!
//! This creature can't block creatures with power 2 or greater.
//! {R}: This creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread 443fe4d15d34, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronclawBuzzardiers
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlocksOnly {
                blockers: Objects::This,
                attackers: &Filter::Not(&power_at_least(2)),
            },
            when: When::AsUsual,
        }),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
