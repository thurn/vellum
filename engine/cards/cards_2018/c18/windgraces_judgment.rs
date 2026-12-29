// Generated from the card store by `just card header`: notes go below the end marker.
//! Windgrace's Judgment {3}{B}{G}
//! Instant
//!
//! For any number of opponents, destroy target nonland permanent that player controls.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OPPONENTS_NONLAND: Filter = Filter::All(&[
    Filter::Not(&Filter::Types(Types::LAND)),
    Filter::Whose(&Players::EachOpponent),
]);

pub static CARD: CardDef = Printed::WindgracesJudgment
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::up_to(u8::MAX, TargetKind::Permanent, OPPONENTS_NONLAND)
                .different(Quality::Controller),
        )
        .effect(&destroy(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::WindgracesJudgment;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Destroys one nonland permanent from each of two opponents")
            .seats(3)
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Forest,
                ],
            )
            .hand(P0, &[SPELL])
            .battlefield(P1, &[Prop::Vanilla, Prop::GreenCreature])
            .battlefield(P2, &[Prop::GreenWhiteCreature])
            .actions(&[
                ME.casts(SPELL),
                ME.target_count(2),
                ME.targets(Prop::Vanilla),
                Resolve,
                Player(P1).controls(Prop::Vanilla, 0),
                Player(P1).controls(Prop::GreenCreature, 1),
                Player(P2).controls(Prop::GreenWhiteCreature, 0),
            ]),
        Scenario::new("Casts with zero targets when opponents have no nonland permanents")
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Forest,
                ],
            )
            .hand(P0, &[SPELL])
            .battlefield(P1, &[Card::Plains])
            .actions(&[
                ME.casts(SPELL),
                Resolve,
                Player(P1).controls(Card::Plains, 1),
            ]),
        Scenario::new("A target stolen before resolution is no longer destroyed")
            .interaction(&[Card::GrabTheReins])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Forest,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[SPELL, Card::GrabTheReins])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(SPELL),
                ME.target_count(1),
                ME.casts(Card::GrabTheReins),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                Resolve,
                Resolve,
                ME.controls(Prop::Vanilla, 1),
            ]),
    ];
}
