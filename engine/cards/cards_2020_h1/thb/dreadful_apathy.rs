// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreadful Apathy {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack or block.
//! {2}{W}: Exile enchanted creature.
// End of the generated card header.
// Phase draft 80f203615dd2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreadfulApathy
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::activated(Cost::mana(mana("{2}{W}"))).effect(&exile(Objects::AttachedTo)),
    ])
    .card();
