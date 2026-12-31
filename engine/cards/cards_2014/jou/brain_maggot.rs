// Generated from the card store by `just card header`: notes go below the end marker.
//! Brain Maggot {1}{B}
//! Enchantment Creature — Insect, 1/1
//!
//! When this creature enters, target opponent reveals their hand and you choose a nonland card from
//! it. Exile that card until this creature leaves the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrainMaggot
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(
                    Zone::Hand,
                    &target_player(),
                    Filter::Not(&Filter::Types(Types::LAND)),
                ),
                Prompt::new(Purpose::Choose).most(1),
            ),
            exile_until_this_leaves(those()),
        ]))])
    .wordings(&[Wording::of(0)
        .says_you_at(&[1])
        .joined(&[Join::And, Join::Stop])
        .refers(&[
            (1, Reference::It),
            (2, Reference::That(ReferenceNoun::Card)),
        ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Brain Maggot killed by Lightning Bolt returns the card it exiled")
                .interaction(&[Card::BloodflowConnoisseur, Card::LightningBolt])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &["Swamp", "Swamp"])
                .hand(P0, &["Brain Maggot", "Brain Maggot"])
                .library(P0, &["Island"; 20])
                .battlefield(P1, &["Mountain", "Mountain"])
                .hand(P1, &["Bloodflow Connoisseur", "Lightning Bolt"])
                .library(P1, &["Island"; 20])
                .actions(&[
                    Action::cast(P0, "Brain Maggot"),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::choose(P0, DecisionKind::ChooseObject, "Bloodflow Connoisseur"),
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Exile,
                        card: Some("Bloodflow Connoisseur"),
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Exile,
                        card: Some("Bloodflow Connoisseur"),
                        count: 1,
                    }),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::cast(P1, "Lightning Bolt"),
                    Action::choose(P1, DecisionKind::Target, "Brain Maggot"),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Brain Maggot",
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Exile,
                        card: Some("Bloodflow Connoisseur"),
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Exile,
                        card: Some("Bloodflow Connoisseur"),
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Hand,
                        card: Some("Bloodflow Connoisseur"),
                        count: 1,
                    }),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Brain Maggot"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some("Lightning Bolt"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Hand,
                        card: Some("Bloodflow Connoisseur"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Exile,
                        card: Some("Bloodflow Connoisseur"),
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Exile,
                        card: Some("Bloodflow Connoisseur"),
                        count: 0,
                    }),
                ]),
        ];
}
