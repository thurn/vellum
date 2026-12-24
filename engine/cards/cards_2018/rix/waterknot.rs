// Generated from the card store by `just card header`: notes go below the end marker.
//! Waterknot {1}{U}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, tap enchanted creature.
//! Enchanted creature doesn't untap during its controller's untap step.
// End of the generated card header.
// Provisional (unread 1b37b72e218c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Waterknot
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&Effect::Tap(Objects::AttachedTo)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
    ])
    .card();
