// Generated from the card store by `just card header`: notes go below the end marker.
//! Coma Veil {4}{U}
//! Enchantment — Aura
//!
//! Enchant artifact or creature
//! Enchanted permanent doesn't untap during its controller's untap step.
// End of the generated card header.
// Provisional (unread 813248276936, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ComaVeil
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
