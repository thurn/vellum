// Generated from the card store by `just card header`: notes go below the end marker.
//! Cage of Hands {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack or block.
//! {1}{W}: Return this Aura to its owner's hand.
// End of the generated card header.
// Phase draft 5fec4008c248: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CageOfHands
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::activated(Cost::mana(mana("{1}{W}"))).effect(&return_to_hand(this())),
    ])
    .card();
