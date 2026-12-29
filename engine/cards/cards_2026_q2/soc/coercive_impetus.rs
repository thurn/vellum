// Generated from the card store by `just card header`: notes go below the end marker.
//! Coercive Impetus {2}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1 and is goaded. (It attacks each combat if able and attacks a
//! player other than you if able.)
//! Whenever enchanted creature attacks, you draw a card and lose 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoerciveImpetus
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::GoadedMatching(Objects::AttachedTo),
            when: When::AsUsual,
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
    ])
    .wordings(&[Wording::of(3).says_you_at(&[0]).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
