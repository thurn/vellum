// Generated from the card store by `just card header`: notes go below the end marker.
//! Roots {3}{G}
//! Enchantment — Aura
//!
//! Enchant creature without flying
//! When this Aura enters, tap enchanted creature.
//! Enchanted creature doesn't untap during its controller's untap step.
// End of the generated card header.
// Phase draft 4bbe1ff92007: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Roots
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Keywords(Keywords::FLYING)),
        ]))),
        when_enters(&Effect::Tap(Objects::AttachedTo)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
    ])
    .card();
