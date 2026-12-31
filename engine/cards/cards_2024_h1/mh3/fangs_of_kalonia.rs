// Generated from the card store by `just card header`: notes go below the end marker.
//! Fangs of Kalonia {1}{G}
//! Sorcery
//!
//! Put a +1/+1 counter on target creature you control, then double the number of +1/+1 counters on
//! each creature that had a +1/+1 counter put on it this way.
//! Overload {4}{G}{G} (You may cast this spell for its overload cost. If you do, change "target" in
//! its text to "each.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FangsOfKalonia
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                double_counters(Objects::GotCounters, CounterKind::PlusOne),
            ])),
        Ability::spell().effect(&sequence(&[
            add_counters(permanents(creature_you_control()), CounterKind::PlusOne, 1),
            double_counters(Objects::GotCounters, CounterKind::PlusOne),
        ])),
    ])
    .casting(&[CastingOption::overload(mana("{4}{G}{G}"), 1)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FANGS: &str = Card::FangsOfKalonia;
    const BEARS: &str = Card::GrizzlyBears;
    const VORINCLEX: &str = Card::VorinclexMonstrousRaider;
    const FOREST: &str = Card::Forest;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Fangs of Kalonia doubles nothing on a creature Vorinclex keeps from getting a counter",
        )
        .interaction(&[VORINCLEX])
        .hand(P0, &[FANGS])
        .battlefield(P0, &[FOREST, FOREST])
        .permanents(
            P0,
            &[Permanent::new(BEARS).counters(CounterKind::PlusOne, 2)],
        )
        .battlefield(P1, &[VORINCLEX])
        .actions(&[
            ME.casts(FANGS),
            ME.creature(BEARS, true),
            Resolve,
            ME.counters(BEARS, CounterKind::PlusOne, 2),
        ]),
        Scenario::new("Hardened Scales adds to each counter Fangs of Kalonia puts and doubles")
            .interaction(&[Card::HardenedScales, Card::ArcboundLancer])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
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
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::HardenedScales,
                ],
            )
            .hand(
                P0,
                &[
                    Card::FangsOfKalonia,
                    Card::FangsOfKalonia,
                    Card::ArcboundLancer,
                ],
            )
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::ArcboundLancer),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::ArcboundLancer,
                    token: false,
                    power: 5,
                    toughness: 5,
                }),
                Action::cast(P0, Card::FangsOfKalonia),
                Action::choose(P0, DecisionKind::Target, Card::GrizzlyBears),
                Action::cast(P0, Card::FangsOfKalonia),
                Action::choose(P0, DecisionKind::Target, Card::ArcboundLancer),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::GrizzlyBears,
                    token: false,
                    power: 7,
                    toughness: 7,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::ArcboundLancer,
                    token: false,
                    power: 15,
                    toughness: 15,
                }),
            ]),
        Scenario::new("Fangs of Kalonia under both Hardened Scales and Vorinclex")
            .interaction(&[
                Card::HardenedScales,
                Card::ArcboundLancer,
                Card::VorinclexMonstrousRaider,
            ])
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
                    Card::Forest,
                    Card::HardenedScales,
                ],
            )
            .hand(
                P0,
                &[
                    Card::FangsOfKalonia,
                    Card::FangsOfKalonia,
                    Card::ArcboundLancer,
                ],
            )
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::VorinclexMonstrousRaider])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::ArcboundLancer),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::choose(
                    P0,
                    DecisionKind::ChooseObject,
                    Card::VorinclexMonstrousRaider,
                ),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::ArcboundLancer,
                    token: false,
                    power: 3,
                    toughness: 3,
                }),
                Action::cast(P0, Card::FangsOfKalonia),
                Action::choose(
                    P0,
                    DecisionKind::ChooseObject,
                    Card::VorinclexMonstrousRaider,
                ),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::ArcboundLancer,
                    token: false,
                    power: 3,
                    toughness: 3,
                }),
            ]),
    ];
}
