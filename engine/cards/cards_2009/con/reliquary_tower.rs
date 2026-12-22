// Generated from the card store by `just card header`: notes go below the end marker.
//! Reliquary Tower
//! Land
//!
//! You have no maximum hand size.
//! {T}: Add {C}.
// End of the generated card header.
// Phase draft 32dfdbbf2ce3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReliquaryTower
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
            when: When::AsUsual,
        }),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
    ])
    .card();
