// Generated from the card store by `just card header`: notes go below the end marker.
//! Camouflage {G}
//! Instant
//!
//! Cast this spell only during your declare attackers step.
//! This turn, instead of declaring blockers, each defending player chooses any number of creatures
//! they control and divides them into a number of piles equal to the number of attacking creatures
//! for whom that player is the defending player. Creatures those players control that can block
//! additional creatures may likewise be put into additional piles. Assign each pile to a different
//! one of those attacking creatures at random. Each creature in a pile that can block the creature
//! that pile is assigned to does so. (Piles can be empty.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Camouflage
    .cast_only_if(&during(
        Some(Players::You),
        TurnPoint::Step(TurnStep::DeclareAttackers),
    ))
    .abilities(&[Ability::spell().effect(&change_rule(
        &RuleChange {
            players: Players::EachPlayer,
            what: Governed::BlocksByRandomPiles,
            when: When::AsUsual,
        },
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // One attacker has the only pile, so nothing is left to chance.
        Scenario::new("Camouflage has a pile of creatures block the one attacker")
            .battlefield(P0, &[Prop::Vanilla, Card::Forest])
            .battlefield(P1, &[Prop::GreenCreature, Prop::Flier])
            .hand(P0, &[Card::Camouflage])
            .actions(&[
                ME.attacks_with(Prop::Vanilla),
                ME.casts(Card::Camouflage),
                Resolve,
                ME.passes(),
                THEM.picks_up_to(Prop::GreenCreature),
                THEM.done_picking(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
            ]),
        Scenario::new("A player leaves Camouflage's pile empty")
            .battlefield(P0, &[Prop::Vanilla, Card::Forest])
            .battlefield(P1, &[Prop::GreenCreature])
            .hand(P0, &[Card::Camouflage])
            .actions(&[
                ME.attacks_with(Prop::Vanilla),
                ME.casts(Card::Camouflage),
                Resolve,
                ME.passes(),
                THEM.done_picking(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
            ]),
    ];
}
