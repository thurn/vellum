// Generated from the card store by `just card header`: notes go below the end marker.
//! Jon Irenicus, Shattered One {2}{U}{B}
//! Legendary Creature — Elf Wizard, 3/3
//!
//! At the beginning of your end step, target opponent gains control of up to one target creature
//! you control. Put two +1/+1 counters on it and tap it. It's goaded for the rest of the game and
//! it gains "This creature can't be sacrificed." (It attacks each combat if able and attacks a
//! player other than you if able.)
//! Whenever a creature you own but don't control attacks, you draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "You own but don't control."
const OWNED_NOT_CONTROLLED: Filter = Filter::All(&[
    Filter::Owned(&Players::You),
    Filter::Not(&Filter::Whose(&Players::You)),
]);

static GOADED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::GoadedMatching(nth_target(1)),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::JonIrenicusShatteredOne
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .targeting(&[
                TargetSpec::opponent(),
                TargetSpec::up_to_one(TargetKind::Permanent, creature_you_control()),
            ])
            .effect(&sequence(&[
                modify(
                    nth_target(1),
                    &[Modification::ControlBy(&target_player())],
                    Duration::Indefinite,
                ),
                add_counters(nth_target(1), CounterKind::PlusOne, 2),
                Effect::Tap(nth_target(1)),
                change_rule(&GOADED, Duration::Indefinite),
                modify(
                    nth_target(1),
                    &[Modification::grant(0)],
                    Duration::Indefinite,
                ),
            ])),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Attacks,
            Subject::A(Filter::All(&[creature(), OWNED_NOT_CONTROLLED])),
        ))
        .effect(&draw(you(), 1)),
    ])
    .grants(&[Ability::rule_change(&CANT_BE_SACRIFICED)])
    .wordings(&[
        Wording::of(0).joined(&[Join::Stop, Join::And, Join::Stop, Join::And]),
        Wording::of(1).says_you(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const JON: &str = Card::JonIrenicusShatteredOne;
    const BOMBARDMENT: &str = Card::GoblinBombardment;
    const TREASON: &str = Card::ActOfTreason;
    const GIFT: &str = Prop::Vanilla;

    const BASE: Scenario = Scenario::setup()
        .battlefield(P0, &[JON, GIFT])
        .library(P0, &[Card::Island; 5])
        .library(P1, &[Card::Island; 5]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("the gift arrives tapped with two counters, must attack and draws a card")
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                ME.passes(),
                ME.target_count(1),
                ME.targets(GIFT),
                Resolve,
                THEM.controls(GIFT, 1),
                THEM.tapped(GIFT, 1),
                THEM.counters(GIFT, CounterKind::PlusOne, 2),
                advance_to(2, TurnStep::DeclareAttackers),
                THEM.attacking(GIFT, 1),
                stack(1),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
            ]),
        BASE.titled("the gift attacks another player, and still does after your next turn")
            .seats(3)
            .library(P2, &[Card::Island; 5])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                ME.passes(),
                ME.targets_player(THEM),
                ME.target_count(1),
                ME.targets(GIFT),
                Resolve,
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(20),
                Player(P2).life(16),
                advance_to(4, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(4, TurnStep::PostcombatMain),
                ME.passes(),
                ME.targets_player(THEM),
                ME.target_count(0),
                Resolve,
                advance_to(5, TurnStep::PostcombatMain),
                ME.life(20),
                Player(P2).life(12),
            ]),
        BASE.titled("neither the opponent nor a later controller can sacrifice the gift")
            .interaction(&[BOMBARDMENT, TREASON])
            .battlefield(
                P0,
                &[
                    JON,
                    GIFT,
                    BOMBARDMENT,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .battlefield(P1, &[BOMBARDMENT])
            .hand(P0, &[TREASON])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                ME.passes(),
                ME.target_count(1),
                ME.targets(GIFT),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.controls(GIFT, 1),
                THEM.can_activate(BOMBARDMENT, false),
                advance_to(2, TurnStep::DeclareAttackers),
                Resolve,
                THEM.passes(),
                ME.passes(),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(TREASON),
                ME.targets(GIFT),
                Resolve,
                ME.controls(GIFT, 1),
                // Jon himself is the only creature that can be sacrificed.
                ME.activates(BOMBARDMENT, 0),
                ME.targets_player(THEM),
                ME.controls(JON, 0),
                ME.controls(GIFT, 1),
            ]),
    ];
}
