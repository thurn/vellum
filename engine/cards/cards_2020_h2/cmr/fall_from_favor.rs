// Generated from the card store by `just card header`: notes go below the end marker.
//! Fall from Favor {2}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, tap enchanted creature and you become the monarch.
//! Enchanted creature doesn't untap during its controller's untap step unless that player is the
//! monarch.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ENCHANTED_DOESNT_UNTAP: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::UntapInUntapStep(Objects::AttachedTo),
    when: When::Never,
};

static CONTROLLER_NOT_MONARCH: Condition = Condition::Not(&Condition::IsPlayer(
    Players::ControllerOf(Objects::AttachedTo),
    Players::Monarch,
));

pub static CARD: CardDef = Printed::FallFromFavor
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&sequence(&[
            Effect::Tap(Objects::AttachedTo),
            become_monarch(you()),
        ])),
        Ability::rule_change(&ENCHANTED_DOESNT_UNTAP).only_if(&CONTROLLER_NOT_MONARCH),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FAVOR: &str = Card::FallFromFavor;
    const LANDS: &[&str] = &[Card::Island; 3];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Taps enchanted creature, makes you the monarch, and keeps it tapped")
            .battlefield(P0, LANDS)
            .hand(P0, &[FAVOR])
            .battlefield(P1, &[Prop::Vanilla])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                ME.casts(FAVOR),
                Resolve,
                Resolve,
                ME.designation(PlayerDesignation::Monarch, true),
                THEM.tapped(Prop::Vanilla, 1),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.tapped(Prop::Vanilla, 1),
            ]),
        Scenario::new("Enchanted creature untaps once its controller takes the monarchy")
            .battlefield(P0, LANDS)
            .hand(P0, &[FAVOR])
            .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
            .library(P0, &[Card::Island; 4])
            .library(P1, &[Card::Island; 4])
            .actions(&[
                ME.casts(FAVOR),
                ME.targets(Prop::Vanilla),
                Resolve,
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Flier),
                advance_to(4, TurnStep::PrecombatMain),
                THEM.designation(PlayerDesignation::Monarch, true),
                THEM.tapped(Prop::Vanilla, 0),
                THEM.controls(Prop::Vanilla, 1),
            ]),
        Scenario::new("Stays tapped when there is no monarch")
            .interaction(&[Card::Stifle])
            .battlefield(P0, &[Card::Island; 4])
            .hand(P0, &[FAVOR, Card::Stifle])
            .permanents(P1, &[Permanent::new(Prop::Vanilla).tapped()])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                ME.casts(FAVOR),
                Resolve,
                ME.casts(Card::Stifle),
                Resolve,
                ME.designation(PlayerDesignation::Monarch, false),
                THEM.designation(PlayerDesignation::Monarch, false),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.tapped(Prop::Vanilla, 1),
            ]),
    ];
}
