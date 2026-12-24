// Generated from the card store by `just card header`: notes go below the end marker.
//! Ice Over {1}{U}
//! Enchantment — Aura
//!
//! Enchant artifact or creature
//! Enchanted permanent doesn't untap during its controller's untap step.
// End of the generated card header.
// Phase draft 1ff297da22ed: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IceOver
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
        ]))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
    ])
    .card();
