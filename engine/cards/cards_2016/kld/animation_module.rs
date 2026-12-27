// Generated from the card store by `just card header`: notes go below the end marker.
//! Animation Module {1}
//! Artifact
//!
//! Whenever one or more +1/+1 counters are put on a permanent you control, you may pay {1}. If you
//! do, create a 1/1 colorless Servo artifact creature token.
//! {3}, {T}: Choose a counter on target permanent or player. Give that permanent or player another
//! counter of that kind.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Animation Module
static SERVO: CardDef = Token::ServoToken.card();

pub static CARD: CardDef = Printed::AnimationModule
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::counters_put(
                    Some(CounterKind::PlusOne),
                    vellum_card::Subject::A(Filter::Whose(&Players::You)),
                )
                .batched()
            },
        )
        .effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            if_then(if_you_do(), &create_tokens(you(), &SERVO, 1)),
        ])),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent_or_player())
            .effect(&duplicate_counter_kind(Recipients::target(
                vellum_card::SpecIx::new(0),
            ))),
    ])
    .card()
    .creating(&[&SERVO]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MODULE: &str = Card::AnimationModule;
    const MARAUDER: &str = Card::AetherbornMarauder;
    const BEAR: &str = Card::GrizzlyBears;
    const REDIRECT: &str = Card::RedirectLightning;
    const SERVO: &str = "Servo Token";
    const SWAMP: &str = Card::Swamp;
    const MOUNTAIN: &str = Card::Mountain;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Animation Module duplicates a chosen kind among poison and energy")
            .battlefield(P0, &[MODULE, SWAMP, SWAMP, SWAMP])
            .player_counters(
                P0,
                &[
                    Counters {
                        kind: CounterKind::Poison,
                        count: 1,
                    },
                    Counters {
                        kind: CounterKind::Energy,
                        count: 1,
                    },
                ],
            )
            .actions(&[
                ME.activates(MODULE, 1),
                ME.targets_player(ME),
                Resolve,
                ME.chooses_counter(CounterKind::Poison),
                ME.player_counters(CounterKind::Poison, 2),
                ME.player_counters(CounterKind::Energy, 1),
            ]),
        Scenario::new("Animation Module reads kinds from a changed target at resolution")
            .interaction(&[REDIRECT])
            .battlefield(P0, &[MODULE, BEAR, SWAMP, SWAMP, SWAMP, MOUNTAIN])
            .hand(P0, &[REDIRECT])
            .player_counters(
                P0,
                &[Counters {
                    kind: CounterKind::Energy,
                    count: 1,
                }],
            )
            .actions(&[
                ME.activates(MODULE, 1),
                ME.targets(BEAR),
                ME.casts(REDIRECT),
                Resolve,
                ME.targets_player(ME),
                Resolve,
                ME.player_counters(CounterKind::Energy, 2),
            ]),
        Scenario::new("Animation Module offers one Servo for a group of moved counters")
            .interaction(&[MARAUDER])
            .permanents(
                P0,
                &[
                    Permanent::new(MODULE),
                    Permanent::new(BEAR).counters(CounterKind::PlusOne, 2),
                    Permanent::new(SWAMP),
                    Permanent::new(SWAMP),
                    Permanent::new(SWAMP),
                    Permanent::new(SWAMP),
                    Permanent::new(SWAMP),
                ],
            )
            .hand(P0, &[MARAUDER])
            .actions(&[
                ME.casts(MARAUDER),
                Resolve,
                Resolve,
                ME.picks_up_to(BEAR),
                ME.picks_up_to(BEAR),
                Resolve,
                ME.yes(),
                ME.counters(MARAUDER, CounterKind::PlusOne, 2),
                ME.controls(SERVO, 1),
            ]),
        Scenario::new("Animation Module does nothing to a target with no counters")
            .battlefield(P0, &[MODULE, BEAR, SWAMP, SWAMP, SWAMP])
            .actions(&[
                ME.activates(MODULE, 1),
                ME.targets(BEAR),
                Resolve,
                ME.counters(BEAR, CounterKind::PlusOne, 0),
            ]),
        Scenario::new("Animation Module duplicates a sole counter kind without asking")
            .permanents(
                P0,
                &[
                    Permanent::new(MODULE),
                    Permanent::new(BEAR).counters(CounterKind::PlusOne, 1),
                    Permanent::new(SWAMP),
                    Permanent::new(SWAMP),
                    Permanent::new(SWAMP),
                    Permanent::new(SWAMP),
                ],
            )
            .actions(&[
                ME.activates(MODULE, 1),
                ME.targets(BEAR),
                Resolve,
                Resolve,
                ME.yes(),
                ME.counters(BEAR, CounterKind::PlusOne, 2),
                ME.controls(SERVO, 1),
            ]),
    ];
}
