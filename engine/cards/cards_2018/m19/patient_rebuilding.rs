// Generated from the card store by `just card header`: notes go below the end marker.
//! Patient Rebuilding {3}{U}{U}
//! Enchantment
//!
//! At the beginning of your upkeep, target opponent mills three cards, then you draw a card for
//! each land card put into their graveyard this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PatientRebuilding
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                mill(target_player(), 3),
                Effect::Draw {
                    player: you(),
                    count: Amount::Count(&Objects::Matching(
                        &Objects::Those,
                        Filter::All(&[Filter::Types(Types::LAND), Filter::InZone(Zone::Graveyard)]),
                    )),
                },
            ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then]).says_you()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PATIENT: &str = Card::PatientRebuilding;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Patient Rebuilding draws you a card for each land the opponent mills")
                .at(2, P1, TurnStep::PostcombatMain)
                .battlefield(P0, &[PATIENT])
                .library(
                    P0,
                    &[Card::Island, Card::Island, Card::Island, Card::Island],
                )
                .library(
                    P1,
                    &[Card::Forest, Prop::Vanilla, Card::Swamp, Card::Mountain],
                )
                .actions(&[
                    advance_to(3, TurnStep::Upkeep),
                    Resolve,
                    THEM.has_cards(Zone::Graveyard, 3),
                    ME.has_cards(Zone::Hand, 2),
                ]),
        ];
}
