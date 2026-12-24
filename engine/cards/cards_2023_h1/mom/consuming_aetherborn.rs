// Generated from the card store by `just card header`: notes go below the end marker.
//! Consuming Aetherborn {3}{B}
//! Creature — Aetherborn Vampire, 2/2
//!
//! Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another
//! creature, it gains the following ability until end of turn.)
//! Lifelink
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConsumingAetherborn
    .keywords(Keywords::LIFELINK)
    .abilities(&[backup(&sequence(&backup_effects(
        1,
        &[Modification::AddKeywords(Keywords::LIFELINK)],
    )))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD: &str = Card::ConsumingAetherborn;
    const LAND: &str = Card::Swamp;
    /// A 2/1 with no abilities to receive the backup.
    const ELK: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] = &[
        // The counter stays after the turn ends; the granted ability does not.
        Scenario::new(
            "Consuming Aetherborn's backup gives lifelink until end of turn and the counter stays",
        )
        .hand(P0, &[CARD])
        .battlefield(P0, &[ELK, LAND, LAND, LAND, LAND])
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
            ME.life(23),
            THEM.life(17),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ELK),
            ME.done_attacking(),
            advance_to(3, TurnStep::EndOfCombat),
            ME.life(23),
            THEM.life(14),
            ME.counters(ELK, CounterKind::PlusOne, 1),
        ]),
        // "Until end of turn" ends with the turn it was given, not at the start of the
        // controller's next turn: the opponent's attacker blocked on turn 2 gains no life.
        Scenario::new("Consuming Aetherborn's lifelink is gone on the opponent's turn")
            .hand(P0, &[CARD])
            .battlefield(P0, &[ELK, LAND, LAND, LAND, LAND])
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
                ME.life(20),
            ]),
    ];
}
