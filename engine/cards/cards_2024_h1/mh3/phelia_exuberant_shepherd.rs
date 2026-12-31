// Generated from the card store by `just card header`: notes go below the end marker.
//! Phelia, Exuberant Shepherd {1}{W}
//! Legendary Creature — Dog, 2/2
//!
//! Flash
//! Whenever Phelia attacks, exile up to one other target nonland permanent. At the beginning of the
//! next end step, return that card to the battlefield under its owner's control. If it entered
//! under your control, put a +1/+1 counter on Phelia.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PheliaExuberantShepherd
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::Not(&Filter::Types(Types::LAND)),
                )
                .other(),
            )
            .effect(&sequence(&[exile(target()), delay_with(1, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &sequence(&[
                return_to_battlefield(carried_object()),
                if_then(
                    Condition::Is(those(), Filter::Whose(&Players::You)),
                    &add_counters(this(), CounterKind::PlusOne, 1),
                ),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DOG: &str = Card::PheliaExuberantShepherd;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Phelia gains a counter when its owner's creature returns without attachments",
        )
        .interaction(&[Card::HolyStrength])
        .hand(P0, &[Card::HolyStrength])
        .permanents(
            P0,
            &[
                Permanent::new(DOG),
                Permanent::new(Prop::Vanilla).counters(CounterKind::PlusOne, 1),
                Permanent::new(Prop::Equipment),
                Permanent::new(Card::Plains),
                Permanent::new(Card::Plains),
            ],
        )
        .actions(&[
            ME.casts(Card::HolyStrength),
            ME.targets(Prop::Vanilla),
            Resolve,
            ME.activates(Prop::Equipment, 1),
            ME.targets(Prop::Vanilla),
            Resolve,
            ME.pt(Prop::Vanilla, 5, 5),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(DOG),
            ME.done_attacking(),
            ME.target_count(1),
            ME.targets(Prop::Vanilla),
            Resolve,
            ME.has(Zone::Exile, Prop::Vanilla, 1),
            ME.has(Zone::Graveyard, Card::HolyStrength, 1),
            ME.controls(Prop::Equipment, 1),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(Prop::Vanilla, 1),
            ME.pt(Prop::Vanilla, 2, 1),
            ME.counters(Prop::Vanilla, CounterKind::PlusOne, 0),
            ME.counters(DOG, CounterKind::PlusOne, 1),
        ]),
        Scenario::new("An opposing permanent returns too late for its end-step trigger")
            .interaction(&[Card::UnderworldBreach])
            .battlefield(P0, &[DOG])
            .battlefield(P1, &[Card::UnderworldBreach, Prop::Equipment])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(DOG),
                ME.target_count(1),
                ME.targets(Card::UnderworldBreach),
                Resolve,
                THEM.has(Zone::Exile, Card::UnderworldBreach, 1),
                advance_to(1, TurnStep::End),
                Resolve,
                stack(0),
                THEM.controls(Card::UnderworldBreach, 1),
                ME.counters(DOG, CounterKind::PlusOne, 0),
            ]),
        Scenario::new("A token exiled by Phelia cannot return")
            .interaction(&[Card::StaffOfTheStoryteller])
            .hand(P0, &[Card::StaffOfTheStoryteller])
            .battlefield(P0, &[DOG, Card::Plains, Card::Plains])
            .actions(&[
                ME.casts(Card::StaffOfTheStoryteller),
                Resolve,
                Resolve,
                Resolve,
                ME.controls("Spirit Token", 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(DOG),
                ME.target_count(1),
                ME.targets("Spirit Token"),
                Resolve,
                ME.controls("Spirit Token", 0),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls("Spirit Token", 0),
                ME.counters(DOG, CounterKind::PlusOne, 0),
            ]),
        Scenario::new("The exiled creature returns after Phelia dies")
            .interaction(&[Card::LightningBolt])
            .hand(P0, &[Card::LightningBolt])
            .battlefield(P0, &[DOG, Prop::Vanilla, Prop::Equipment, Card::Mountain])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(DOG),
                ME.done_attacking(),
                ME.target_count(1),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets(DOG),
                Resolve,
                ME.has(Zone::Graveyard, DOG, 1),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
            ]),
        Scenario::new("Phelia can attack without choosing a target")
            .battlefield(P0, &[DOG, Prop::Vanilla, Card::Plains])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(DOG),
                ME.done_attacking(),
                ME.target_count(0),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                advance_to(1, TurnStep::End),
                ME.controls(Prop::Vanilla, 1),
                ME.counters(DOG, CounterKind::PlusOne, 0),
            ]),
        Scenario::new("A card Phelia exiled returns though Phelia dies afterwards")
            .interaction(&[Card::Memnite, Card::DoomBlade])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::PheliaExuberantShepherd,
                    Card::Memnite,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[Card::DoomBlade])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Attacker, Card::PheliaExuberantShepherd),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 1 }),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::DoomBlade),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(Card::Memnite),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(Card::Memnite),
                    count: 0,
                }),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::Upkeep,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::PheliaExuberantShepherd,
                    count: 0,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::Memnite,
                    count: 1,
                }),
            ]),
        Scenario::new("A card Phelia exiled returns though Ephemerate blinks Phelia afterwards")
            .interaction(&[Card::Memnite, Card::Ephemerate])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[Card::PheliaExuberantShepherd, Card::Memnite, Card::Plains],
            )
            .hand(P0, &[Card::Ephemerate])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Attacker, Card::PheliaExuberantShepherd),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 1 }),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::Ephemerate),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(Card::Memnite),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(Card::Memnite),
                    count: 0,
                }),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::Upkeep,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::PheliaExuberantShepherd,
                    count: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::PheliaExuberantShepherd,
                    token: false,
                    power: 2,
                    toughness: 2,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::Memnite,
                    count: 1,
                }),
            ]),
    ];
}
