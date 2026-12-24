// Generated from the card store by `just card header`: notes go below the end marker.
//! Eternity Snare {5}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, draw a card.
//! Enchanted creature doesn't untap during its controller's untap step.
// End of the generated card header.
// Phase draft 324e0c22ce87: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EternitySnare
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&draw(you(), 1)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
    ])
    .card();
