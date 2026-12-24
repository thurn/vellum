// Generated from the card store by `just card header`: notes go below the end marker.
//! Reliquary Tower
//! Land
//!
//! You have no maximum hand size.
//! {T}: Add {C}.
// End of the generated card header.
// Provisional (unread 32dfdbbf2ce3, rulings, ui): `just set debt` says what is left to settle.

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
