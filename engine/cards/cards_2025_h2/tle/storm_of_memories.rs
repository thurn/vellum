// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm of Memories {2}{R}{R}{R}
//! Sorcery
//!
//! Storm (When you cast this spell, copy it for each spell cast before it this turn.)
//! Exile an instant or sorcery card with mana value 3 or less from your graveyard at random. You
//! may cast it without paying its mana cost. If that spell would be put into a graveyard, exile it
//! instead.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormOfMemories
    .abilities(&[
        Ability::storm(),
        Ability::spell().effect(&sequence(&[
            choose_at_random(cards_in(
                Zone::Graveyard,
                &you(),
                Filter::All(&[
                    instant_or_sorcery(),
                    Filter::stat(Stat::ManaValue, Comparison::AtMost, StatValue::Number(3)),
                ]),
            )),
            exile(those()),
            may_cast_on(you(), those(), &const { CastTerms::FREE.exiled_instead() }),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A Storm of Memories copy casts its card though the original declines")
                .interaction(&[Card::DayOfJudgment, Card::LightningBolt])
                .seed(0)
                .at(1, P0, TurnStep::Untap)
                .battlefield(
                    P0,
                    &[
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .hand(P0, &[Card::LightningBolt, Card::StormOfMemories])
                .graveyard(P0, &[Card::LightningBolt, Card::DayOfJudgment])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, Card::LightningBolt),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                    Action::cast(P0, Card::StormOfMemories),
                    Action::answer(
                        P0,
                        DecisionKind::CastOffer,
                        Pick::Cast {
                            card: Card::LightningBolt,
                            face: FaceIx::FRONT,
                            costs: Castings::NONE,
                        },
                    ),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                    Action::answer(P0, DecisionKind::CastOffer, Pick::Pass),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 14,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Exile,
                        card: Some(Card::LightningBolt),
                        count: 2,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::LightningBolt),
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::DayOfJudgment),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::StormOfMemories),
                        count: 1,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: Card::Mountain,
                        count: 6,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P1,
                        card: Card::Mountain,
                        count: 0,
                    }),
                ]),
        ];
}
