// Generated from the card store by `just card header`: notes go below the end marker.
//! Relic Runner {1}{U}
//! Creature — Human Rogue, 2/1
//!
//! This creature can't be blocked if you've cast a historic spell this turn. (Artifacts,
//! legendaries, and Sagas are historic.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RelicRunner
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })
    .only_if(&Condition::CastSpellThisTurn(
        Players::You,
        &Filter::Historic,
    ))])
    .card();
