// Generated from the card store by `just card header`: notes go below the end marker.
//! Urza's Miter {3}
//! Artifact
//!
//! Whenever an artifact you control is put into a graveyard from the battlefield, if it wasn't
//! sacrificed, you may pay {3}. If you do, draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARTIFACT_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::UrzasMiter
    .abilities(&[Ability::triggered(&ARTIFACT_DIES)
        .only_if(&Condition::Not(&Condition::Sacrificed(
            Objects::TriggeredOn,
        )))
        .effect(&sequence(&[
            may_pay(you(), mana("{3}")),
            if_then(if_you_do(), &draw(you(), 1)),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MITER: &str = Card::UrzasMiter;
    const IRONWORKS: &str = Card::KrarkClanIronworks;
    const STORM: &str = Card::Shatterstorm;
    const STONE: &str = Card::MindStone;
    const SHATTER: &str = Card::Shatter;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::setup()
            .titled("A destroyed artifact lets its controller pay {3} for a card")
            .interaction(&[STONE, SHATTER])
            .battlefield(
                P0,
                &[
                    MITER,
                    STONE,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[SHATTER])
            .actions(&[
                ME.casts(SHATTER),
                ME.targets(STONE),
                Resolve,
                Resolve,
                ME.yes(),
                ME.has_cards(Zone::Hand, 1),
            ]),
        Scenario::setup()
            .titled("A sacrificed artifact draws nothing")
            .interaction(&[IRONWORKS, STONE])
            .battlefield(
                P0,
                &[
                    MITER,
                    IRONWORKS,
                    STONE,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .actions(&[
                ME.activates(IRONWORKS, 0),
                ME.picks(STONE),
                stack(0),
                ME.has(Zone::Graveyard, STONE, 1),
                ME.has_cards(Zone::Hand, 0),
            ]),
        Scenario::setup()
            .titled("Artifacts destroyed together trigger once each, the Miter among them")
            .interaction(&[STONE, STORM])
            .battlefield(
                P0,
                &[
                    MITER,
                    STONE,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[STORM])
            .library(P0, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(STORM),
                Resolve,
                ME.chooses(DecisionKind::TriggerOrder, MITER),
                Resolve,
                ME.yes(),
                Resolve,
                ME.yes(),
                ME.has_cards(Zone::Hand, 2),
            ]),
    ];
}
