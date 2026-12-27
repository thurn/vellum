// Generated from the card store by `just card header`: notes go below the end marker.
//! Grappling Hook {4}
//! Artifact — Equipment
//!
//! Equipped creature has double strike.
//! Whenever equipped creature attacks, you may have target creature block it this turn if able.
//! Equip {4}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrapplingHook
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .target(&TargetSpec::creature())
        .effect(&may(
            you(),
            &change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BlocksIfAble {
                        blockers: target(),
                        attackers: Objects::AttachedTo,
                    },
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        )),
        Ability::equip(mana("{4}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
