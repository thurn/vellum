// Generated from the card store by `just card header`: notes go below the end marker.
//! Metallic Mimic {2}
//! Artifact Creature — Shapeshifter, 2/1
//!
//! As this creature enters, choose a creature type.
//! This creature is the chosen type in addition to its other types.
//! Each other creature you control of the chosen type enters with an additional +1/+1 counter on
//! it.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MetallicMimic
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::Chosen {
                kind: ChosenKind::CreatureType,
                set: false,
            }],
        }),
        Ability::replacing(&Replacement::others_enter_with_counters(
            &Filter::All(&[
                creature(),
                yours(),
                Filter::Chosen(ChosenKind::CreatureType),
            ]),
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MIMIC: &str = Card::MetallicMimic;
    const ELF: &str = Card::LlanowarElves;
    const HUMAN: &str = Card::MotherOfRunes;
    const CHANGELING: &str = Card::UniversalAutomaton;
    const COUNTER: CounterKind = CounterKind::PlusOne;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Metallic Mimic becomes an Elf and gives a counter only to your entering Elves",
        )
        .interaction(&[ELF, HUMAN])
        .battlefield(
            P0,
            &[
                Card::Forest,
                Card::Forest,
                Card::Forest,
                Card::Plains,
                Card::Plains,
                Card::Plains,
            ],
        )
        .battlefield(P1, &[Card::Forest])
        .hand(P0, &[MIMIC, ELF, HUMAN])
        .hand(P1, &[ELF])
        .actions(&[
            ME.casts(MIMIC),
            Resolve,
            ME.chooses_named("Elf"),
            ME.has_subtype(MIMIC, Subtype::Elf, true),
            ME.has_subtype(MIMIC, Subtype::Shapeshifter, true),
            ME.counters(MIMIC, COUNTER, 0),
            ME.casts(ELF),
            Resolve,
            ME.counters(ELF, COUNTER, 1),
            ME.casts(HUMAN),
            Resolve,
            ME.counters(HUMAN, COUNTER, 0),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(ELF),
            Resolve,
            THEM.counters(ELF, COUNTER, 0),
        ]),
        Scenario::new("The second Metallic Mimic gets one counter from the first")
            .interaction(&[Card::FireMagic])
            .battlefield(P0, &[Card::Plains; 4])
            .hand(P0, &[MIMIC, MIMIC, Card::Mountain, Card::FireMagic])
            .actions(&[
                ME.casts(MIMIC),
                Resolve,
                ME.chooses_named("Shapeshifter"),
                ME.counters(MIMIC, COUNTER, 0),
                ME.casts(MIMIC),
                Resolve,
                ME.chooses_named("Shapeshifter"),
                ME.controls(MIMIC, 2),
                // One damage kills the first Mimic and leaves the second as the only survivor.
                ME.plays(Card::Mountain),
                ME.casts(Card::FireMagic),
                Resolve,
                ME.controls(MIMIC, 1),
                ME.counters(MIMIC, COUNTER, 1),
            ]),
        Scenario::new("A changeling enters with a counter when Metallic Mimic chose Elf")
            .interaction(&[CHANGELING, ELF])
            .battlefield(P0, &[Card::Plains; 3])
            .hand(P0, &[MIMIC, CHANGELING, ELF])
            .actions(&[
                ME.casts(MIMIC),
                Resolve,
                ME.chooses_named("Elf"),
                ME.casts(CHANGELING),
                Resolve,
                ME.counters(CHANGELING, COUNTER, 1),
            ]),
        Scenario::new("An Elf entering alongside Metallic Mimic gets no counter")
            .interaction(&[Card::ToothAndNail, ELF])
            .battlefield(P0, &[Card::Forest; 7])
            .hand(P0, &[Card::ToothAndNail, MIMIC, ELF])
            .actions(&[
                ME.casts(Card::ToothAndNail),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                Resolve,
                ME.picks_up_to(MIMIC),
                ME.picks_up_to(ELF),
                ME.chooses_named("Elf"),
                ME.has_subtype(MIMIC, Subtype::Elf, true),
                ME.counters(ELF, COUNTER, 0),
            ]),
        Scenario::new("A Shapeshifter entering as an Elf copy gets a counter")
            .interaction(&[Card::QuicksilverGargantuan, ELF])
            .battlefield(P0, &[Card::Island; 9])
            .battlefield(P1, &[ELF])
            .hand(P0, &[MIMIC, Card::QuicksilverGargantuan])
            .actions(&[
                ME.casts(MIMIC),
                Resolve,
                ME.chooses_named("Elf"),
                ME.casts(Card::QuicksilverGargantuan),
                Resolve,
                ME.picks_up_to(ELF),
                ME.counters(ELF, COUNTER, 1),
            ]),
        Scenario::new("a Warrior Metallic Mimic gets a counter from a Warrior lord")
            .interaction(&["Bramblewood Paragon"])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Forest", "Forest", "Bramblewood Paragon"])
            .hand(P0, &["Metallic Mimic", "Metallic Mimic"])
            .library(P0, &[Card::Island; 10])
            .library(P1, &[Card::Island; 10])
            .actions(&[
                Action::cast(P0, "Metallic Mimic"),
                Action::answer(
                    P0,
                    DecisionKind::ChooseObject,
                    Pick::Named { name: "Warrior" },
                ),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Metallic Mimic",
                    count: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Metallic Mimic",
                    token: false,
                    power: 3,
                    toughness: 2,
                }),
            ]),
        Scenario::new(
            "Hardened Scales adds to the counter Metallic Mimic gives an entering Construct",
        )
        .interaction(&[Card::HardenedScales, Card::HangarbackWalker])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                Card::HardenedScales,
                Card::Wastes,
                Card::Wastes,
                Card::Wastes,
                Card::Wastes,
            ],
        )
        .hand(P0, &[Card::MetallicMimic, Card::HangarbackWalker])
        .library(P0, &[Card::Island; 20])
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::cast(P0, Card::MetallicMimic),
            Action::answer(
                P0,
                DecisionKind::ChooseObject,
                Pick::Named { name: "Construct" },
            ),
            Action::cast(P0, Card::HangarbackWalker),
            Action::answer(P0, DecisionKind::X, Pick::Number { n: 1 }),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Controls {
                player: P0,
                card: Card::MetallicMimic,
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: Card::HangarbackWalker,
                count: 1,
            }),
            Action::assert(Assertion::Counters {
                player: P0,
                card: Card::HangarbackWalker,
                kind: CounterKind::PlusOne,
                count: 3,
            }),
            Action::assert(Assertion::Pt {
                player: P0,
                card: Card::HangarbackWalker,
                token: false,
                power: 3,
                toughness: 3,
            }),
        ]),
Scenario::new("Hardened Scales adds to the counters of a creature Vigor Mortis returns beside Metallic Mimic").interaction(&[Card::SilvercoatLion, Card::HardenedScales, Card::VigorMortis])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[Card::HardenedScales, Card::Forest, Card::Forest, Card::Swamp, Card::Swamp])
    .hand(P0, &[Card::MetallicMimic, Card::VigorMortis])
    .graveyard(P0, &[Card::SilvercoatLion])
    .library(P0, &[Card::Island; 20])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::cast(P0, Card::MetallicMimic),
        Action::answer(P0, DecisionKind::ChooseObject, Pick::Named { name: "Cat" }),
        Action::pass(P1),
        Action::pass(P1),
        Action::cast(P0, Card::VigorMortis),
        Action::pass(P0),
        Action::AdvanceTo { turn: 3, step: TurnStep::BeginningOfCombat },
        Action::assert(Assertion::Controls { player: P0, card: Card::MetallicMimic, count: 1 }),
        Action::assert(Assertion::Controls { player: P0, card: Card::SilvercoatLion, count: 1 }),
        Action::assert(Assertion::Counters { player: P0, card: Card::SilvercoatLion, kind: CounterKind::PlusOne, count: 3 }),
        Action::assert(Assertion::Pt { player: P0, card: Card::SilvercoatLion, token: false, power: 5, toughness: 5 }),
        Action::assert(Assertion::Count { player: P0, zone: Zone::Graveyard, card: Some(Card::VigorMortis), count: 1 }),
    ]),
    ];
}
