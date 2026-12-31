// Generated from the card store by `just card header`: notes go below the end marker.
//! Acidic Dagger {4}
//! Artifact
//!
//! {4}, {T}: Whenever target creature deals combat damage to a non-Wall creature this turn, destroy
//! that non-Wall creature. When the targeted creature leaves the battlefield this turn, sacrifice
//! this artifact. Activate only before blockers are declared.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::AcidicDagger
    .abilities(&[
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .only_if(&Condition::During {
                turn: None,
                point: TurnPoint::BeforeStep(TurnStep::DeclareBlockers),
            })
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                delay_with(1, target()),
                delay_with(2, target()),
            ])),
        Ability::triggered(
            &const {
                Trigger::deals_damage(
                    Subject::Carried(Filter::Any),
                    Dealing::Combat,
                    DealtTo::Permanent(
                        &const {
                            Filter::All(&[
                                Filter::Types(Types::CREATURE),
                                Filter::Not(&Filter::Subtype(Subtype::Wall)),
                            ])
                        },
                    ),
                )
                .until(Duration::EndOfTurn)
            },
        )
        .effect(&destroy(Objects::TriggeredOn)),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Leaves,
                    Subject::Carried(Filter::Any),
                )
                .until(Duration::EndOfTurn)
            },
        )
        .effect(&sacrifice(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
