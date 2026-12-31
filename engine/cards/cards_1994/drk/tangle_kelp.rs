// Generated from the card store by `just card header`: notes go below the end marker.
//! Tangle Kelp {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, tap enchanted creature.
//! Enchanted creature doesn't untap during its controller's untap step if it attacked during its
//! controller's last turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TangleKelp
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&Effect::Tap(Objects::AttachedTo)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        })
        .only_if(&Condition::Is(
            Objects::AttachedTo,
            Filter::AttackedDuringControllersLastTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KELP: &str = Card::TangleKelp;
    const THEIRS: &str = Prop::Vanilla;

    /// P1's turn, with Tangle Kelp in P0's hand and a creature that P1 may attack with.
    const fn theirs(name: &'static str) -> Scenario {
        Scenario::new(name)
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P0, &[KELP])
            .battlefield(P1, &[THEIRS])
            .library(P0, &[Card::Island; 5])
            .library(P1, &[Card::Island; 5])
    }

    pub const SCENARIOS: &[Scenario] = &[
        theirs("a creature that attacked in its controller's last turn stays tapped, for one turn")
            .battlefield(P0, &[Card::Island])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(THEIRS),
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(KELP),
                Resolve,
                Resolve,
                THEM.tapped(THEIRS, 1),
                advance_to(4, TurnStep::PrecombatMain),
                THEM.tapped(THEIRS, 1),
                advance_to(6, TurnStep::PrecombatMain),
                THEM.tapped(THEIRS, 0),
            ]),
        theirs("a creature that didn't attack untaps")
            .battlefield(P0, &[Card::Island])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.done_attacking(),
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(KELP),
                Resolve,
                Resolve,
                THEM.tapped(THEIRS, 1),
                advance_to(4, TurnStep::PrecombatMain),
                THEM.tapped(THEIRS, 0),
            ]),
        // It attacked during P1's last turn. P0 controls it now, and it didn't attack during P0's.
        theirs("the last turn that counts is that of the player who controls the creature now")
            .interaction(&[Card::ControlMagic])
            .battlefield(P0, &[Card::Island; 5])
            .hand(P0, &[KELP, Card::ControlMagic])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(THEIRS),
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(Card::ControlMagic),
                Resolve,
                ME.casts(KELP),
                Resolve,
                Resolve,
                ME.tapped(THEIRS, 1),
                advance_to(5, TurnStep::PrecombatMain),
                ME.tapped(THEIRS, 0),
            ]),
    ];
}
