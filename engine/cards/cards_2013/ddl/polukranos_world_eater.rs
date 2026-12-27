// Generated from the card store by `just card header`: notes go below the end marker.
//! Polukranos, World Eater {2}{G}{G}
//! Legendary Creature — Hydra, 5/5
//!
//! {X}{X}{G}: Monstrosity X. (If this creature isn't monstrous, put X +1/+1 counters on it and it
//! becomes monstrous.)
//! When Polukranos becomes monstrous, it deals X damage divided as you choose among any number of
//! target creatures your opponents control. Each of those creatures deals damage equal to its power
//! to Polukranos.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PolukranosWorldEater
    .abilities(&[
        Ability::activated(Cost::mana(mana("{X}{X}{G}"))).effect(&Effect::Monstrosity(Amount::X)),
        Ability::triggered(&Trigger::BECOMES_MONSTROUS)
            .target(&TargetSpec::up_to_x(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&sequence(&[
                deal_x_divided(),
                damage_from(
                    target(),
                    &Recipients::Permanents(this()),
                    Amount::Power(target()),
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const POLUKRANOS: &str = Card::PolukranosWorldEater;

    const FORESTS: &[&str] = &[
        POLUKRANOS,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Forest,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        // 4 damage back and then Rage's 4 are lethal to the 8/8.
        Scenario::new("The damage dealt back to Polukranos stays on it")
            .interaction(&[Card::RageOfPurphoros])
            .hand(P0, &[Card::RageOfPurphoros])
            .battlefield(
                P0,
                &[
                    POLUKRANOS,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla, Prop::GreenCreature])
            .library(P0, &[Card::Forest])
            .actions(&[
                ME.activates(POLUKRANOS, 0),
                ME.x(3),
                Resolve,
                ME.target_count(2),
                ME.targets(Prop::Vanilla),
                ME.answers(DecisionKind::ChooseObject, Pick::Number { n: 2 }),
                Resolve,
                ME.casts(Card::RageOfPurphoros),
                ME.targets(POLUKRANOS),
                Resolve,
                ME.done_picking(),
                ME.controls(POLUKRANOS, 0),
            ]),
        // 2 to the Sambar and 1 to the Bears, which survive. Both deal their power back.
        Scenario::new("Polukranos divides monstrosity's X and is damaged back")
            .battlefield(P0, FORESTS)
            .battlefield(P1, &[Prop::Vanilla, Prop::GreenCreature])
            .actions(&[
                ME.activates(POLUKRANOS, 0),
                ME.x(3),
                Resolve,
                ME.target_count(2),
                ME.targets(Prop::Vanilla),
                ME.answers(DecisionKind::ChooseObject, Pick::Number { n: 2 }),
                Resolve,
                ME.counters(POLUKRANOS, CounterKind::PlusOne, 3),
                THEM.controls(Prop::Vanilla, 0),
                THEM.controls(Prop::GreenCreature, 1),
                ME.controls(POLUKRANOS, 1),
            ]),
        Scenario::new("Polukranos with X of zero becomes monstrous and damages nothing")
            .battlefield(P0, FORESTS)
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.activates(POLUKRANOS, 0),
                ME.x(0),
                Resolve,
                ME.monstrous(POLUKRANOS, true),
                THEM.controls(Prop::Vanilla, 1),
            ]),
    ];
}
