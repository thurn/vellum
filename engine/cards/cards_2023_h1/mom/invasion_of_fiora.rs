// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of Fiora {4}{B}{B}
//! Battle — Siege, defense 4
//!
//! (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's
//! defeated, exile it, then cast it transformed.)
//! When this Siege enters, choose one or both —
//! • Destroy all legendary creatures.
//! • Destroy all nonlegendary creatures.
//!
//! Marchesa, Resolute Monarch
//! Legendary Creature — Human Noble, 3/6
//!
//! Menace, deathtouch
//! Whenever Marchesa attacks, remove all counters from up to one target permanent.
//! At the beginning of your upkeep, if you haven't been dealt combat damage since your last turn,
//! you draw a card and you lose 1 life.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::InvasionOfFiora,
    PrintedShape::InvasionOfFiora,
    &[
        Printed::InvasionOfFiora.abilities(&[
            Ability::siege(),
            Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose(
                ModeCount::range(1, 2),
                &[
                    Mode::new(
                        &destroy(permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Supertypes(Supertypes::LEGENDARY),
                        ]))),
                        &[],
                    ),
                    Mode::new(
                        &destroy(permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
                        ]))),
                        &[],
                    ),
                ],
            )),
        ]),
        Printed::MarchesaResoluteMonarch
            .keywords(Keywords::MENACE.union(Keywords::DEATHTOUCH))
            .abilities(&[
                whenever_attacks(&Effect::Counters(
                    CounterEffect::RemoveAllCounters(target()),
                ))
                .target(&TargetSpec::up_to_one(TargetKind::Permanent, Filter::Any)),
                Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                    .only_if(&Condition::Compare(
                        Amount::Tally(
                            Players::You,
                            Tally::CombatDamageTaken,
                            Span::SinceYourLastTurn,
                        ),
                        Comparison::Equal,
                        Amount::Fixed(0),
                    ))
                    .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
            ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SIEGE: &str = Card::InvasionOfFiora;
    const LEGEND: &str = Card::ThaliaGuardianOfThraben;

    const fn mode(n: u8) -> Action {
        ME.answers(DecisionKind::Mode, Pick::Number { n: n as u64 })
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Invasion of Fiora can destroy the nonlegendary creatures alone")
            .interaction(&[LEGEND])
            .battlefield(P0, &[Card::Swamp; 7])
            .battlefield(P1, &[LEGEND, Prop::Vanilla])
            .hand(P0, &[SIEGE])
            .actions(&[
                ME.casts(SIEGE),
                Resolve,
                mode(1),
                ME.answers(DecisionKind::Mode, Pick::Pass),
                Resolve,
                THEM.controls(LEGEND, 1),
                THEM.controls(Prop::Vanilla, 0),
            ]),
        Scenario::new("Marchesa draws and loses 1 life when no combat damage was dealt to you")
            .at(2, P1, TurnStep::PrecombatMain)
            .permanents(P0, &[Permanent::new(SIEGE).transformed()])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.life(19),
                ME.has_cards(Zone::Hand, 1),
            ]),
        Scenario::new("Marchesa does not draw after you were dealt combat damage")
            .permanents(P0, &[Permanent::new(SIEGE).transformed()])
            .battlefield(P1, &[Prop::Vanilla])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.answers(DecisionKind::Attacker, Pick::Done),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(3, TurnStep::Upkeep),
                stack(0),
                ME.life(18),
            ]),
        Scenario::new("A defeated Invasion of Fiora is cast transformed as its back face")
            .interaction(&[
                Card::BellowingBruiser,
                Card::BloodResearcher,
                Card::LichsCaress,
                Card::EmrakulThePromisedEnd,
            ])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .battlefield(
                P0,
                &[
                    Card::BellowingBruiser,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[Card::InvasionOfFiora])
            .library(P0, &[Card::Island; 20])
            .permanents(
                P1,
                &[
                    Permanent::new(Card::BloodResearcher).tapped(),
                    Permanent::new(Card::EmrakulThePromisedEnd),
                    Permanent::new(Card::Swamp),
                    Permanent::new(Card::Swamp),
                    Permanent::new(Card::Swamp),
                    Permanent::new(Card::Swamp),
                    Permanent::new(Card::Swamp),
                ],
            )
            .hand(P1, &[Card::LichsCaress])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, Card::InvasionOfFiora),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Mode, Pick::Number { n: 0 }),
                Action::answer(P0, DecisionKind::Mode, Pick::Pass),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::InvasionOfFiora,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: Card::EmrakulThePromisedEnd,
                    count: 0,
                }),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Attacker, Card::BellowingBruiser),
                Action::choose(P0, DecisionKind::AttackTarget, Card::InvasionOfFiora),
                Action::answer(
                    P0,
                    DecisionKind::CastOffer,
                    Pick::Cast {
                        card: Card::InvasionOfFiora,
                        face: FaceIx::BACK,
                        costs: Castings::NONE,
                    },
                ),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::MarchesaResoluteMonarch,
                    count: 1,
                }),
                Action::pass(P0),
                Action::cast(P1, Card::LichsCaress),
                Action::choose(P1, DecisionKind::Target, Card::BellowingBruiser),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Counters {
                    player: P1,
                    card: Card::BloodResearcher,
                    kind: CounterKind::PlusOne,
                    count: 1,
                }),
                Action::pass(P1),
                Action::choose(P1, DecisionKind::Attacker, Card::BloodResearcher),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 17,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 0,
                }),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 17,
                }),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Attacker, Card::MarchesaResoluteMonarch),
                Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 1 }),
                Action::choose(P0, DecisionKind::Target, Card::BloodResearcher),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::EndOfCombat,
                },
                Action::assert(Assertion::Counters {
                    player: P1,
                    card: Card::BloodResearcher,
                    kind: CounterKind::PlusOne,
                    count: 0,
                }),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 5,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 3,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 16,
                }),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 5,
                    step: TurnStep::DeclareAttackers,
                },
            ]),
    ];
}
