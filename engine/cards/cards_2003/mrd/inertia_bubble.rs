// Generated from the card store by `just card header`: notes go below the end marker.
//! Inertia Bubble {1}{U}
//! Enchantment — Aura
//!
//! Enchant artifact
//! Enchanted artifact doesn't untap during its controller's untap step.
// End of the generated card header.
// Provisional (unread bf29c230d0dc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InertiaBubble
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::ARTIFACT))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
    ])
    .card();
