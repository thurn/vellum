// Generated from the card store by `just card header`: notes go below the end marker.
//! Incriminating Impetus {2}{B/R}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, suspect enchanted creature. (It has menace and can't block.)
//! Enchanted creature gets +2/+2 and is goaded. (It attacks each combat if able and attacks a
//! player other than you if able.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IncriminatingImpetus
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::ENTERS).effect(&Effect::Keyword(&KeywordEffect::Designation(
            DesignationEffect::Suspect(Objects::AttachedTo),
        ))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::GoadedMatching(Objects::AttachedTo),
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
