// Generated from the card store by `just card header`: notes go below the end marker.
//! Chrome Host Seedshark {2}{U}
//! Creature — Phyrexian Shark, 2/4
//!
//! Flying
//! Whenever you cast a noncreature spell, incubate X, where X is that spell's mana value. (Create
//! an Incubator token with X +1/+1 counters on it and "{2}: Transform this token." It transforms
//! into a 0/0 Phyrexian artifact creature.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChromeHostSeedshark
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .where_x()
            .effect(&Effect::Keyword(&crate::tokens::incubate(
                Amount::ManaValue(Objects::TriggeredOn),
            ))),
    ])
    .card()
    .creating(&[&crate::tokens::INCUBATOR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::INCUBATOR_TOKEN;

    const SHARK: &str = Card::ChromeHostSeedshark;
    const CHALICE: &str = Card::ChaliceOfTheVoid;
    const BACK: &str = "Phyrexian Token";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Chrome Host Seedshark incubates before the spell resolves")
            .battlefield(P0, &[SHARK, Card::Plains, Card::Plains, Card::Plains])
            .battlefield(P1, &[Card::Forest])
            .hand(P0, &[Prop::Artifact])
            .actions(&[
                ME.casts(Prop::Artifact),
                Resolve,
                stack(1),
                ME.counters(INCUBATOR_TOKEN, CounterKind::PlusOne, 1),
                Resolve,
                ME.can_activate(INCUBATOR_TOKEN, true),
                ME.activates(INCUBATOR_TOKEN, 0),
                Resolve,
                ME.controls(INCUBATOR_TOKEN, 0),
                ME.counters(BACK, CounterKind::PlusOne, 1),
                ME.token_pt(BACK, 1, 1),
            ]),
        Scenario::new("Chrome Host Seedshark counts both values of X on the stack")
            .interaction(&[CHALICE])
            .battlefield(
                P0,
                &[
                    SHARK,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[CHALICE, Card::Island])
            .actions(&[
                ME.casts(CHALICE),
                ME.x(1),
                Resolve,
                ME.counters(INCUBATOR_TOKEN, CounterKind::PlusOne, 2),
                Resolve,
                ME.can_activate(INCUBATOR_TOKEN, true),
            ]),
        Scenario::new("Chrome Host Seedshark incubates zero")
            .interaction(&[CHALICE])
            .battlefield(P0, &[SHARK, Card::Island, Card::Island])
            .hand(P0, &[CHALICE])
            .actions(&[
                ME.casts(CHALICE),
                ME.x(0),
                Resolve,
                Resolve,
                ME.counters(INCUBATOR_TOKEN, CounterKind::PlusOne, 0),
                ME.activates(INCUBATOR_TOKEN, 0),
                Resolve,
                ME.controls(INCUBATOR_TOKEN, 0),
                ME.controls(BACK, 0),
            ]),
        Scenario::new("Chrome Host Seedshark loses the token in response to transform")
            .interaction(&[Card::Disenchant])
            .battlefield(P0, &[SHARK, Card::Plains, Card::Plains, Card::Plains])
            // A second removal spell lets the opponent act between the two resolutions.
            .battlefield(P1, &[Card::Plains; 4])
            .hand(P0, &[Prop::Artifact])
            .hand(P1, &[Card::Disenchant; 2])
            .actions(&[
                ME.casts(Prop::Artifact),
                Resolve,
                Resolve,
                ME.activates(INCUBATOR_TOKEN, 0),
                THEM.casts(Card::Disenchant),
                THEM.targets(INCUBATOR_TOKEN),
                Resolve,
                ME.controls(INCUBATOR_TOKEN, 0),
                stack(1),
                Resolve,
                ME.controls(BACK, 0),
            ]),
        Scenario::new("Chrome Host Seedshark and a copied trigger incubate separately")
            .interaction(&[Card::StrionicResonator, Card::Disenchant])
            .battlefield(
                P0,
                &[
                    SHARK,
                    Card::StrionicResonator,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[Card::Plains; 2])
            .hand(P0, &[Prop::Artifact])
            .hand(P1, &[Card::Disenchant])
            .actions(&[
                ME.casts(Prop::Artifact),
                ME.passes(),
                // Respond to the opponent so smart stops offer the activation.
                THEM.casts(Card::Disenchant),
                ME.activates(Card::StrionicResonator, 0),
                Resolve,
                stack(4),
                Resolve,
                ME.controls(INCUBATOR_TOKEN, 1),
                Resolve,
                ME.controls(Card::StrionicResonator, 0),
                Resolve,
                ME.controls(INCUBATOR_TOKEN, 2),
                Resolve,
                ME.can_activate(INCUBATOR_TOKEN, false),
            ]),
        Scenario::new("Chrome Host Seedshark loses a tapped Incubator to another player")
            .interaction(&[Card::StealArtifact])
            .battlefield(P1, &[SHARK])
            .permanents(
                P1,
                &[Permanent::token(INCUBATOR_TOKEN)
                    .tapped()
                    .counters(CounterKind::PlusOne, 3)],
            )
            .battlefield(P0, &[Card::Island; 6])
            .hand(P0, &[Card::StealArtifact])
            .actions(&[
                ME.casts(Card::StealArtifact),
                Resolve,
                ME.activates(INCUBATOR_TOKEN, 0),
                Resolve,
                ME.tapped(BACK, 1),
                ME.token_pt(BACK, 3, 3),
                THEM.controls(BACK, 0),
            ]),
    ];
}
