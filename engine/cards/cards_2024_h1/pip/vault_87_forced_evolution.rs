// Generated from the card store by `just card header`: notes go below the end marker.
//! Vault 87: Forced Evolution {3}{G}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Gain control of target non-Mutant creature for as long as you control this Saga.
//! II — Put a +1/+1 counter on target creature you control. It becomes a Mutant in addition to its
//! other types.
//! III — Draw cards equal to the greatest power among Mutants you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Vault87ForcedEvolution
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Subtype(Subtype::Mutant)),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::WhileSource(SourceBound::YOU_CONTROL),
            )),
        Ability::chapter(2)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                modify(
                    target(),
                    &[Modification::AddSubtype(Subtype::Mutant)],
                    Duration::Indefinite,
                ),
            ])),
        Ability::chapter(3).effect(&Effect::Draw {
            player: you(),
            count: Amount::Greatest(
                Stat::Power,
                &permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Mutant),
                    Filter::Whose(&Players::You),
                ])),
            ),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Vault 87 gives back the Memnite it took as a Mutant")
                .interaction(&[Card::TropicalIsland, Card::Memnite])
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
                    ],
                )
                .hand(P0, &[Card::Vault87ForcedEvolution])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::Memnite])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::Vault87ForcedEvolution),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::Memnite,
                        count: 1,
                    }),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 5,
                        step: TurnStep::Upkeep,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::Memnite,
                        count: 1,
                    }),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 5,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: Card::Memnite,
                        count: 1,
                    }),
                    Action::assert(Assertion::Counters {
                        player: P1,
                        card: Card::Memnite,
                        kind: CounterKind::PlusOne,
                        count: 1,
                    }),
                    Action::assert(Assertion::Subtype {
                        player: P1,
                        card: Card::Memnite,
                        subtype: vellum_card::Subtype::Mutant,
                        has: true,
                    }),
                    Action::assert(Assertion::Subtype {
                        player: P1,
                        card: Card::Memnite,
                        subtype: vellum_card::Subtype::Construct,
                        has: true,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Hand,
                        card: None,
                        count: 4,
                    }),
                ]),
        ];
}
