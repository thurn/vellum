// Generated from the card store by `just card header`: notes go below the end marker.
//! Lifestream's Blessing {4}{G}{G}
//! Instant
//!
//! Draw X cards, where X is the greatest power among creatures you controlled as you cast this
//! spell. If this spell was cast from exile, you gain twice X life.
//! Foretell {4}{G} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GREATEST_POWER_AS_CAST: Amount = Amount::AsCast(&Amount::Greatest(
    Stat::Power,
    &permanents(creature_you_control()),
));

pub static CARD: CardDef = Printed::LifestreamsBlessing
    .abilities(&[
        Ability::spell().where_x().effect(&sequence(&[
            Effect::Draw {
                player: you(),
                count: GREATEST_POWER_AS_CAST,
            },
            if_then(
                Condition::CastFrom(Objects::This, Zone::Exile),
                &Effect::GainLife {
                    player: you(),
                    amount: Amount::Times(2, &GREATEST_POWER_AS_CAST),
                },
            ),
        ])),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{4}{G}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BLESSING: &str = Card::LifestreamsBlessing;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Twincast's copy of Lifestream's Blessing draws nothing, since it was never cast",
        )
        .interaction(&[
            Card::TropicalIsland,
            Card::TrainedJackal,
            Card::HillGiant,
            Card::Twincast,
        ])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                Card::TropicalIsland,
                Card::TropicalIsland,
                Card::TropicalIsland,
                Card::TropicalIsland,
                Card::TropicalIsland,
                Card::TropicalIsland,
                Card::TropicalIsland,
                Card::TropicalIsland,
                Card::TrainedJackal,
            ],
        )
        .hand(P0, &[Card::LifestreamsBlessing, Card::Twincast])
        .library(P0, &[Card::Island; 20])
        .battlefield(P1, &[Card::HillGiant])
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::cast(P0, Card::LifestreamsBlessing),
            Action::cast(P0, Card::Twincast),
            Action::pass(P0),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PostcombatMain,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: None,
                count: 1,
            }),
            Action::assert(Assertion::Life {
                player: P0,
                life: 20,
            }),
        ]),
        Scenario::new(
            "Lifestream's Blessing counts the greatest power before Ashcoat Bear arrives",
        )
        .interaction(&[Card::TrainedJackal, Card::AshcoatBear, Card::HillGiant])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                Card::Forest,
                Card::Forest,
                Card::Forest,
                Card::Forest,
                Card::Forest,
                Card::Forest,
                Card::Forest,
                Card::Forest,
                Card::TrainedJackal,
            ],
        )
        .hand(P0, &[Card::LifestreamsBlessing, Card::AshcoatBear])
        .library(P0, &[Card::Island; 20])
        .battlefield(P1, &[Card::HillGiant])
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::cast(P0, Card::LifestreamsBlessing),
            Action::cast(P0, Card::AshcoatBear),
            Action::pass(P0),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PostcombatMain,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: None,
                count: 1,
            }),
            Action::assert(Assertion::Life {
                player: P0,
                life: 20,
            }),
        ]),
        // Cast from hand with a 2/2: draws 2 cards and does not gain life.
        Scenario::new("cast from hand draws greatest power without life gain")
            .hand(P0, &[BLESSING])
            .battlefield(
                P0,
                &[
                    Card::GrizzlyBears,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .library(P0, &[Card::Plains, Card::Plains, Card::Plains])
            .actions(&[
                ME.casts(BLESSING),
                Resolve,
                ME.has_cards(Zone::Hand, 2),
                ME.life(20),
            ]),
    ];
}
