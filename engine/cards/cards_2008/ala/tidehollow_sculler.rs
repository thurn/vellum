// Generated from the card store by `just card header`: notes go below the end marker.
//! Tidehollow Sculler {W}{B}
//! Artifact Creature — Zombie, 2/2
//!
//! When this creature enters, target opponent reveals their hand and you choose a nonland card from
//! it. Exile that card.
//! When this creature leaves the battlefield, return the exiled card to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TidehollowSculler
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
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
                exile_linked(those()),
            ])),
        Ability::triggered(&Trigger::LEAVES).effect(&return_to_hand(exiled_with_this())),
    ])
    .wordings(&[
        Wording::of(0)
            .says_you_at(&[1])
            .joined(&[Join::And, Join::Stop])
            .refers(&[
                (1, Reference::It),
                (2, Reference::That(ReferenceNoun::Card)),
            ]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Tidehollow Sculler sacrificed to Bloodflow Connoisseur returns the card it exiled",
    )
    .interaction(&[Card::BloodflowConnoisseur, Card::LightningBolt])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(
        P0,
        &[
            "Swamp", "Swamp", "Island", "Island", "Plains", "Plains", "Plains", "Mountain",
        ],
    )
    .hand(P0, &["Tidehollow Sculler", "Lightning Bolt"])
    .library(P0, &["Island"; 20])
    .hand(P1, &["Bloodflow Connoisseur"])
    .library(P1, &["Island"; 20])
    .actions(&[
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Hand,
            card: Some("Bloodflow Connoisseur"),
            count: 1,
        }),
        Action::cast(P0, "Tidehollow Sculler"),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::BeginningOfCombat,
        },
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Hand,
            card: Some("Bloodflow Connoisseur"),
            count: 0,
        }),
        Action::pass(P0),
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::EndOfCombat,
        },
        Action::assert(Assertion::Controls {
            player: P0,
            card: "Tidehollow Sculler",
            count: 1,
        }),
        Action::pass(P0),
        Action::cast(P0, "Lightning Bolt"),
        Action::choose(P0, DecisionKind::Target, "Tidehollow Sculler"),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::End,
        },
        Action::assert(Assertion::Controls {
            player: P0,
            card: "Tidehollow Sculler",
            count: 0,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Hand,
            card: Some("Bloodflow Connoisseur"),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Hand,
            card: Some("Bloodflow Connoisseur"),
            count: 1,
        }),
        Action::assert(Assertion::Controls {
            player: P0,
            card: "Tidehollow Sculler",
            count: 0,
        }),
    ])];
}
