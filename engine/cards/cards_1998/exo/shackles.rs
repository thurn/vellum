// Generated from the card store by `just card header`: notes go below the end marker.
//! Shackles {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature doesn't untap during its controller's untap step.
//! {W}: Return this Aura to its owner's hand.
// End of the generated card header.
// Phase draft fcae67f9fb1d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Shackles
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::activated(Cost::mana(mana("{W}"))).effect(&return_to_hand(this())),
    ])
    .card();
