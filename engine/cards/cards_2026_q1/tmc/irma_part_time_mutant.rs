// Generated from the card store by `just card header`: notes go below the end marker.
//! Irma, Part-Time Mutant {2}{U}
//! Legendary Creature — Human Mutant Shapeshifter, 1/1
//!
//! At the beginning of combat on your turn, Irma becomes a copy of up to one other target creature
//! you control, except her name is Irma, Part-Time Mutant and she has this ability. Then put a
//! +1/+1 counter on her.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IrmaPartTimeMutant
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(
                &TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&sequence(&[
                become_copy_except(this(), target(), ExceptIx::new(0)),
                add_counters(this(), CounterKind::PlusOne, 1),
            ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen]).refers(&[
        (1, Reference::It),
        (2, Reference::Name),
        (3, Reference::It),
        (4, Reference::It),
    ])])
    .excepts(&[CopyException(&[
        CopyChange::Name("Irma, Part-Time Mutant"),
        CopyChange::Has(GrantIx::new(0)),
    ])])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(
                &TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&sequence(&[
                become_copy_except(this(), target(), ExceptIx::new(0)),
                add_counters(this(), CounterKind::PlusOne, 1),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Irma copying a Clone of Craw Wurm becomes a Wurm with a +1/+1 counter")
            .interaction(&[Card::Clone, Card::CrawWurm])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .battlefield(
                P0,
                &[
                    Card::IrmaPartTimeMutant,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[Card::Clone])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::CrawWurm])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, Card::Clone),
                Action::choose(P0, DecisionKind::ChooseUpTo, Card::CrawWurm),
                Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 1 }),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::IrmaPartTimeMutant,
                    count: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::IrmaPartTimeMutant,
                    token: false,
                    power: 7,
                    toughness: 5,
                }),
                Action::assert(Assertion::Subtype {
                    player: P0,
                    card: Card::IrmaPartTimeMutant,
                    subtype: vellum_card::Subtype::Wurm,
                    has: true,
                }),
                Action::assert(Assertion::Subtype {
                    player: P0,
                    card: Card::IrmaPartTimeMutant,
                    subtype: vellum_card::Subtype::Shapeshifter,
                    has: false,
                }),
            ]),
        Scenario::new("Irma copying a Synth Infiltrator copy of Craw Wurm is a Synth Wurm")
            .interaction(&[Card::CrawWurm, Card::SynthInfiltrator])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .battlefield(
                P0,
                &[
                    Card::IrmaPartTimeMutant,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[Card::SynthInfiltrator])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::CrawWurm])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, Card::SynthInfiltrator),
                Action::choose(P0, DecisionKind::ChooseUpTo, Card::CrawWurm),
                Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 1 }),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::IrmaPartTimeMutant,
                    count: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::IrmaPartTimeMutant,
                    token: false,
                    power: 7,
                    toughness: 5,
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(Card::IrmaPartTimeMutant),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(16),
                        types: vellum_card::Types(5),
                        subtypes: vellum_card::Subtypes([
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                            274_877_906_944,
                            8_388_608,
                        ]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(0),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((7, 5)),
                    },
                }),
                Action::assert(Assertion::Subtype {
                    player: P0,
                    card: Card::IrmaPartTimeMutant,
                    subtype: vellum_card::Subtype::Synth,
                    has: true,
                }),
                Action::assert(Assertion::Subtype {
                    player: P0,
                    card: Card::IrmaPartTimeMutant,
                    subtype: vellum_card::Subtype::Wurm,
                    has: true,
                }),
            ]),
    ];
}
