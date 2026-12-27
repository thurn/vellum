// Generated from the card store by `just card header`: notes go below the end marker.
//! Controlled Instincts {U}
//! Enchantment — Aura
//!
//! Enchant red or green creature
//! Enchanted creature doesn't untap during its controller's untap step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ControlledInstincts
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::RED.union(Colors::GREEN)),
        ]))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
    ])
    .card();
