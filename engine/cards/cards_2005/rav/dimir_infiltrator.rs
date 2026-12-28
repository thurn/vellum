// Generated from the card store by `just card header`: notes go below the end marker.
//! Dimir Infiltrator {U}{B}
//! Creature — Spirit, 1/3
//!
//! This creature can't be blocked.
//! Transmute {1}{U}{B} ({1}{U}{B}, Discard this card: Search your library for a card with the same
//! mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a
//! sorcery.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DimirInfiltrator
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::transmute(mana("{1}{U}{B}")),
    ])
    .card();
