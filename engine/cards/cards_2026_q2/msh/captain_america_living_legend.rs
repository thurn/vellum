// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain America, Living Legend {1}{W}{U}
//! Legendary Creature — Human Soldier Hero, 3/4
//!
//! Vigilance
//! Whenever a creature you control becomes tapped during your turn, if it's the first time that
//! creature has become tapped this turn, untap it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::CaptainAmericaLivingLegend
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(
        &const { Trigger::becomes_tapped(Subject::A(creature_you_control())) },
    )
    .triggers_while(&Condition::All(&[
        Condition::TurnOf(Players::You),
        Condition::FirstTimeTappedThisTurn(Objects::TriggeredOn),
    ]))
    .effect(&Effect::Untap(that_card()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CAPTAIN: &str = Card::CaptainAmericaLivingLegend;
    /// "{T}: This creature deals 1 damage to any target."
    const SORCERER: &str = Card::ProdigalSorcerer;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Captain America untaps a creature the first time it taps each turn")
            .interaction(&[SORCERER])
            .battlefield(P0, &[CAPTAIN, SORCERER])
            .actions(&[
                ME.activates(SORCERER, 0),
                ME.targets_player(THEM),
                stack(2),
                Resolve,
                ME.tapped(SORCERER, 0),
                Resolve,
                ME.activates(SORCERER, 0),
                ME.targets_player(THEM),
                stack(1),
                Resolve,
                ME.tapped(SORCERER, 1),
                THEM.life(18),
            ]),
        Scenario::new("Captain America untaps each attacker, for each its first time")
            .battlefield(P0, &[CAPTAIN, Prop::Vanilla, Prop::GreenCreature])
            .actions(&[
                ME.attacks_with(Prop::Vanilla),
                ME.attacks_with(Prop::GreenCreature),
                ME.done_attacking(),
                ME.chooses(DecisionKind::TriggerOrder, CAPTAIN),
                stack(2),
                Resolve,
                Resolve,
                ME.tapped(Prop::Vanilla, 0),
                ME.tapped(Prop::GreenCreature, 0),
            ]),
        Scenario::new("Captain America does nothing in an opponent's turn")
            .interaction(&[SORCERER])
            // A creature to cast keeps player 0 in the main phase.
            .hand(P0, &[Prop::GreenCreature])
            .battlefield(P0, &[Card::Forest, Card::Forest])
            .battlefield(P1, &[CAPTAIN, SORCERER])
            .actions(&[
                ME.passes(),
                THEM.activates(SORCERER, 0),
                THEM.targets_player(ME),
                ME.life(19),
                THEM.tapped(SORCERER, 1),
            ]),
    ];
}
