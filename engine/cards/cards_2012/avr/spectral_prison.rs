// Generated from the card store by `just card header`: notes go below the end marker.
//! Spectral Prison {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature doesn't untap during its controller's untap step.
//! When enchanted creature becomes the target of a spell, sacrifice this Aura.
// End of the generated card header.
// Provisional (unread 14dec7bb8dcf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpectralPrison
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::BecomesTargetOfSpell,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&sacrifice(this())),
    ])
    .card();
