// Generated from the card store by `just card header`: notes go below the end marker.
//! Elusive Krasis {1}{G}{U}
//! Creature — Fish Mutant, 0/4
//!
//! This creature can't be blocked.
//! Evolve (Whenever a creature you control enters, if that creature has greater power or toughness
//! than this creature, put a +1/+1 counter on this creature.)
// End of the generated card header.
// Phase draft dd6d0e1ed593: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElusiveKrasis
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::evolve(),
    ])
    .card();
