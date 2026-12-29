// Generated from the card store by `just card header`: notes go below the end marker.
//! Martial Impetus {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1 and is goaded. (It attacks each combat if able and attacks a
//! player other than you if able.)
//! Whenever enchanted creature attacks, each other creature that's attacking one of your opponents
//! gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MartialImpetus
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
        .effect(&modify(
            permanents(Filter::All(&[
                creature(),
                Filter::AttackingPlayer(&Players::EachOpponent),
                Filter::Not(&Filter::OneOf(&Objects::AttachedTo)),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
