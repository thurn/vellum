// Generated from the card store by `just card header`: notes go below the end marker.
//! Cage of Hands {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack or block.
//! {1}{W}: Return this Aura to its owner's hand.
// End of the generated card header.
// Provisional (unread 5fec4008c248, rulings, ui): `just set debt` says what is left to settle.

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
