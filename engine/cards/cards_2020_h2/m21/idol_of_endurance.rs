// Generated from the card store by `just card header`: notes go below the end marker.
//! Idol of Endurance {2}{W}
//! Artifact
//!
//! When this artifact enters, exile all creature cards with mana value 3 or less from your
//! graveyard until this artifact leaves the battlefield.
//! {1}{W}, {T}: Until end of turn, you may cast a creature spell from among cards exiled with this
//! artifact without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IdolOfEndurance
    .abilities(&[
        when_enters(&exile_until_this_leaves(cards_in(
            Zone::Graveyard,
            &you(),
            Filter::All(&[creature(), mana_value_at_most(3)]),
        ))),
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::TAP])).effect(&permit_cast(
            you(),
            Objects::ExiledWithThis,
            Duration::EndOfTurn,
            CastTerms::FREE.spells(&creature()).once(),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Idol of Endurance returns the cards from both of Panharmonicon's triggers")
            .interaction(&[Card::BoneyardWurm, Card::Disenchant, Card::Panharmonicon])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Panharmonicon,
                    Card::BoneyardWurm,
                    Card::BoneyardWurm,
                ],
            )
            .hand(P0, &[Card::IdolOfEndurance, Card::Disenchant])
            .graveyard(P0, &["Squire"])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::IdolOfEndurance),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::activate(P0, Card::IdolOfEndurance, 1),
                Action::pass(P0),
                Action::cast(P0, Card::BoneyardWurm),
                Action::cast(P0, Card::Disenchant),
                Action::choose(P0, DecisionKind::Target, Card::IdolOfEndurance),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::BoneyardWurm,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::IdolOfEndurance,
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Squire"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::BoneyardWurm),
                    count: 1,
                }),
            ]),
        Scenario::new(
            "Idol of Endurance untapped by Voltaic Key casts two exiled creatures in a turn",
        )
        .interaction(&[Card::VoltaicKey])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::VoltaicKey,
            ],
        )
        .hand(P0, &[Card::IdolOfEndurance])
        .graveyard(P0, &["Squire", "Glory Seeker"])
        .library(P0, &[Card::Island; 20])
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::cast(P0, Card::IdolOfEndurance),
            Action::pass(P0),
            Action::pass(P0),
            Action::activate(P0, Card::IdolOfEndurance, 1),
            Action::pass(P0),
            Action::cast(P0, "Squire"),
            Action::pass(P0),
            Action::activate(P0, Card::VoltaicKey, 0),
            Action::choose(P0, DecisionKind::Target, Card::IdolOfEndurance),
            Action::activate(P0, Card::IdolOfEndurance, 1),
            Action::cast(P0, "Glory Seeker"),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Controls {
                player: P0,
                card: "Squire",
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: "Glory Seeker",
                count: 1,
            }),
        ]),
    ];
}
