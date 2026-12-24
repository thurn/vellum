// Generated from the card store by `just card header`: notes go below the end marker.
//! Orcish Veteran {2}{R}
//! Creature — Orc, 2/2
//!
//! This creature can't block white creatures with power 2 or greater.
//! {R}: This creature gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread 713073e7424a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrcishVeteran
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlocksOnly {
                blockers: Objects::This,
                attackers: &Filter::Not(&Filter::All(&[
                    Filter::Colors(Colors::WHITE),
                    power_at_least(2),
                ])),
            },
            when: When::AsUsual,
        }),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
