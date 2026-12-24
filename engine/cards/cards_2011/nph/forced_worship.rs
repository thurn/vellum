// Generated from the card store by `just card header`: notes go below the end marker.
//! Forced Worship {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack.
//! {2}{W}: Return this Aura to its owner's hand.
// End of the generated card header.
// Phase draft c822db1e11fa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForcedWorship
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack {
                attackers: Objects::AttachedTo,
                unless_defender_controls: None,
            },
            when: When::Never,
        }),
        Ability::activated(Cost::mana(mana("{2}{W}"))).effect(&return_to_hand(this())),
    ])
    .card();
