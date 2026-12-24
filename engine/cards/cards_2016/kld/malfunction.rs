// Generated from the card store by `just card header`: notes go below the end marker.
//! Malfunction {3}{U}
//! Enchantment — Aura
//!
//! Enchant artifact or creature
//! When this Aura enters, tap enchanted permanent.
//! Enchanted permanent doesn't untap during its controller's untap step.
// End of the generated card header.
// Phase draft 4d1140366aad: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Malfunction
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
        ]))),
        when_enters(&Effect::Tap(Objects::AttachedTo)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
    ])
    .card();
