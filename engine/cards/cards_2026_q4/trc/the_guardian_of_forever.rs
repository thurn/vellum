// Generated from the card store by `just card header`: notes go below the end marker.
//! The Guardian of Forever {3}
//! Legendary Artifact Creature — Construct, 0/6
//!
//! Defender
//! {4}, Sacrifice another nontoken creature: Return that card to the battlefield under its owner's
//! control at the beginning of the next end step.
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheGuardianOfForever
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{4}"),
            &[CostPart::sacrifice_another(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Token),
            ]))],
        ))
        .effect(&delay_with(1, Objects::Paid(CostAction::Sacrifice))),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GUARDIAN: &str = Card::TheGuardianOfForever;
    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The sacrificed creature returns at the next end step")
                .battlefield(
                    P0,
                    &[
                        GUARDIAN,
                        Prop::Vanilla,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .actions(&[
                    ME.activates(GUARDIAN, 0),
                    Resolve,
                    ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                    advance_to(1, TurnStep::End),
                    Resolve,
                    ME.controls(Prop::Vanilla, 1),
                ]),
        ];
}
