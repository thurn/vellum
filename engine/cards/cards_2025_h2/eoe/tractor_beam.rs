// Generated from the card store by `just card header`: notes go below the end marker.
//! Tractor Beam {2}{U}{U}
//! Enchantment — Aura
//!
//! Enchant creature or Spacecraft
//! When this Aura enters, tap enchanted permanent.
//! You control enchanted permanent.
//! Enchanted permanent doesn't untap during its controller's untap step.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TractorBeam
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Spacecraft),
        ]))),
        when_enters(&Effect::Tap(Objects::AttachedTo)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Control],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
    ])
    .card();
