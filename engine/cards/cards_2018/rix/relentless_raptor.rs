// Generated from the card store by `just card header`: notes go below the end marker.
//! Relentless Raptor {R}{W}
//! Creature — Dinosaur, 3/3
//!
//! Vigilance
//! This creature attacks or blocks each combat if able.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::RelentlessRaptor
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlocksAnyIfAble(Objects::This),
            when: When::AsUsual,
        }),
    ])
    .card();
