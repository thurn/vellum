// Generated from the card store by `just card header`: notes go below the end marker.
//! Mastery of the Unseen {1}{W}
//! Enchantment
//!
//! Whenever a permanent you control is turned face up, you gain 1 life for each creature you
//! control.
//! {3}{W}: Manifest the top card of your library. (Put it onto the battlefield face down as a 2/2
//! creature. Turn it face up any time for its mana cost if it's a creature card.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MasteryOfTheUnseen
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::TurnedFaceUp,
            vellum_card::Subject::A(Filter::Whose(&Players::You)),
        ))
        .effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::Count(&permanents(creature_you_control())),
        }),
        Ability::activated(Cost::mana(mana("{3}{W}")))
            .effect(&Effect::manifest_top(&Players::You, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MASTERY: &str = Card::MasteryOfTheUnseen;
    const BEARS: &str = Prop::GreenCreature;
    const GATEKEEPER: &str = Card::UnyieldingGatekeeper;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Its ability manifests the top card of the library")
            .battlefield(
                P0,
                &[
                    MASTERY,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .library(P0, &[BEARS, Card::Forest])
            .actions(&[
                ME.activates(MASTERY, 1),
                Resolve,
                ME.face_down(BEARS, 1),
                ME.pt(BEARS, 2, 2),
                ME.tapped(Card::Plains, 4),
            ]),
        Scenario::new("A manifested creature turned face up for its mana cost gains 1 life")
            .permanents(P0, &[Permanent::new(BEARS).manifested()])
            .battlefield(P0, &[MASTERY, Card::Forest, Card::Forest])
            .actions(&[
                Action::TurnFaceUp {
                    player: P0,
                    card: BEARS,
                },
                ME.face_down(BEARS, 0),
                Resolve,
                ME.life(21),
            ]),
        Scenario::new("A manifested instant card stays face down and gains no life")
            .battlefield(
                P0,
                &[
                    MASTERY,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .library(P0, &[Prop::Instant, Card::Island])
            .actions(&[
                ME.activates(MASTERY, 1),
                Resolve,
                ME.face_down(Prop::Instant, 1),
                ME.has(Zone::Hand, Prop::Instant, 0),
                ME.life(20),
            ]),
        Scenario::new("A disguised creature turned face up also triggers it")
            .interaction(&[GATEKEEPER])
            .permanents(P0, &[Permanent::new(GATEKEEPER).face_down()])
            .battlefield(P0, &[MASTERY, Card::Plains, Card::Plains])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                Action::TurnFaceUp {
                    player: P0,
                    card: GATEKEEPER,
                },
                ME.chooses(DecisionKind::TriggerOrder, MASTERY),
                ME.targets(Prop::Vanilla),
                Resolve,
                Resolve,
                ME.face_down(GATEKEEPER, 0),
                ME.life(21),
            ]),
    ];
}
