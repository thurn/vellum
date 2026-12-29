// Generated from the card store by `just card header`: notes go below the end marker.
//! Tale of Katara and Toph {2}{G}
//! Enchantment
//!
//! Creatures you control have "Whenever this creature becomes tapped for the first time during each
//! of your turns, put a +1/+1 counter on it."
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const FIRST_TAP: Ability = Ability::triggered(&Trigger::becomes_tapped(Subject::This))
    .triggers_while(&Condition::All(&[
        Condition::TurnOf(Players::You),
        Condition::FirstTimeTappedThisTurn(Objects::TriggeredOn),
    ]))
    .effect(&add_counters(this(), CounterKind::PlusOne, 1));

pub static CARD: CardDef = Printed::TaleOfKataraAndToph
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(creature_you_control()),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[FIRST_TAP])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TALE: &str = Card::TaleOfKataraAndToph;
    /// "{T}: This creature deals 1 damage to any target."
    const SORCERER: &str = Card::ProdigalSorcerer;
    /// "{W} Instant — Untap target permanent."
    const UNTAP: &str = Card::BurstOfEnergy;
    /// "{T}: Prevent the next 1 damage that would be dealt to any target this turn."
    const HEALER: &str = Card::SamiteHealer;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Tale puts a +1/+1 counter on the first tap each turn, not the second")
            .interaction(&[SORCERER, UNTAP])
            .hand(P0, &[UNTAP])
            .battlefield(P0, &[TALE, SORCERER, Card::Plains])
            .actions(&[
                ME.activates(SORCERER, 0),
                ME.targets_player(THEM),
                stack(2),
                Resolve,
                Resolve,
                ME.counters(SORCERER, CounterKind::PlusOne, 1),
                ME.casts(UNTAP),
                ME.targets(SORCERER),
                Resolve,
                ME.activates(SORCERER, 0),
                ME.targets_player(THEM),
                stack(1),
                Resolve,
                ME.counters(SORCERER, CounterKind::PlusOne, 1),
                THEM.life(18),
            ]),
        Scenario::new("Tale tracks each creature's first tap separately")
            .interaction(&[SORCERER, HEALER])
            .battlefield(P0, &[TALE, SORCERER, HEALER])
            .actions(&[
                ME.activates(SORCERER, 0),
                ME.targets_player(THEM),
                stack(2),
                Resolve,
                Resolve,
                ME.counters(SORCERER, CounterKind::PlusOne, 1),
                ME.activates(HEALER, 0),
                ME.targets_player(ME),
                stack(2),
                Resolve,
                Resolve,
                ME.counters(HEALER, CounterKind::PlusOne, 1),
            ]),
        Scenario::new("Tale does not trigger on an opponent's turn")
            .interaction(&[SORCERER])
            // A creature to cast keeps player 0 in the main phase.
            .hand(P0, &[Prop::GreenCreature])
            .battlefield(P0, &[Card::Forest, Card::Forest])
            .battlefield(P1, &[TALE, SORCERER])
            .actions(&[
                ME.passes(),
                THEM.activates(SORCERER, 0),
                THEM.targets_player(ME),
                ME.life(19),
                THEM.counters(SORCERER, CounterKind::PlusOne, 0),
            ]),
        Scenario::new("Tale ignores a creature tapped earlier in the turn before gaining it")
            .interaction(&[SORCERER, UNTAP])
            .hand(P0, &[TALE, UNTAP])
            .battlefield(
                P0,
                &[
                    SORCERER,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Plains,
                ],
            )
            .actions(&[
                ME.activates(SORCERER, 0),
                ME.targets_player(THEM),
                stack(1),
                Resolve,
                ME.casts(TALE),
                Resolve,
                ME.casts(UNTAP),
                ME.targets(SORCERER),
                Resolve,
                ME.activates(SORCERER, 0),
                ME.targets_player(THEM),
                stack(1),
                Resolve,
                ME.counters(SORCERER, CounterKind::PlusOne, 0),
                THEM.life(18),
            ]),
    ];
}
