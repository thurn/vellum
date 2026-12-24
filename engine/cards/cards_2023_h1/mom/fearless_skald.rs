// Generated from the card store by `just card header`: notes go below the end marker.
//! Fearless Skald {4}{R}
//! Creature — Dwarf Berserker, 3/2
//!
//! Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another
//! creature, it gains the following ability until end of turn.)
//! Double strike
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FearlessSkald
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[backup(&sequence(&backup_effects(
        1,
        &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    )))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD: &str = Card::FearlessSkald;
    const LAND: &str = Card::Mountain;
    /// A 2/1 with no abilities to receive the backup.
    const ELK: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] = &[
        // The counter stays after the turn ends; the granted ability does not.
        Scenario::new(
            "Fearless Skald's backup gives double strike until end of turn and the counter stays",
        )
        .hand(P0, &[CARD])
        .battlefield(P0, &[ELK, LAND, LAND, LAND, LAND, LAND])
        .actions(&[
            ME.casts(CARD),
            Resolve,
            ME.targets(ELK),
            Resolve,
            ME.counters(ELK, CounterKind::PlusOne, 1),
            ME.pt(ELK, 3, 2),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ELK),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(14),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ELK),
            ME.done_attacking(),
            advance_to(3, TurnStep::EndOfCombat),
            THEM.life(11),
            ME.counters(ELK, CounterKind::PlusOne, 1),
        ]),
        // "Until end of turn" ends with the turn it was given, not at the start of the
        // controller's next turn: blocking on turn 2 without double strike, the 3/2 creature
        // dies to the 2-power attacker instead of killing it first.
        Scenario::new("Fearless Skald's double strike is gone on the opponent's turn")
            .hand(P0, &[CARD])
            .battlefield(P0, &[ELK, LAND, LAND, LAND, LAND, LAND])
            .battlefield(P1, &[Prop::Vanilla])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                ME.casts(CARD),
                Resolve,
                ME.targets(ELK),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.answers(DecisionKind::Attacker, Pick::Done),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                Action::choose(P0, DecisionKind::Blocker, ELK),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::EndOfCombat),
                ME.has(Zone::Graveyard, ELK, 1),
            ]),
    ];
}
