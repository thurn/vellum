// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghor-Clan Wrecker {3}{R}
//! Creature — Human Warrior, 2/2
//!
//! Riot (This creature enters with your choice of a +1/+1 counter or haste.)
//! Menace (This creature can't be blocked except by two or more creatures.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhorClanWrecker
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::riot()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WRECKER: &str = Card::GhorClanWrecker;
    const MOUNTAINS: &[&str] = &[Card::Mountain; 4];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Ghor-Clan Wrecker takes haste and attacks the turn it enters")
            .hand(P0, &[WRECKER])
            .battlefield(P0, MOUNTAINS)
            .actions(&[
                ME.casts(WRECKER),
                Resolve,
                ME.no(),
                ME.pt(WRECKER, 2, 2),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(WRECKER),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(18),
            ]),
        Scenario::new("Ghor-Clan Wrecker takes the counter and can't attack the turn it enters")
            .hand(P0, &[WRECKER])
            .battlefield(P0, MOUNTAINS)
            .actions(&[
                ME.casts(WRECKER),
                Resolve,
                ME.yes(),
                ME.counters(WRECKER, CounterKind::PlusOne, 1),
                ME.pt(WRECKER, 3, 3),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(20),
            ]),
        // Its ruling: the haste lasts indefinitely, and another player who gains control of it
        // can attack with it at once.
        Scenario::new("Ghor-Clan Wrecker keeps haste under another player's control")
            .interaction(&[Card::ControlMagic])
            .hand(P0, &[WRECKER])
            .battlefield(P0, MOUNTAINS)
            .hand(P1, &[Card::ControlMagic])
            .battlefield(P1, &[Card::Island; 4])
            .actions(&[
                ME.casts(WRECKER),
                Resolve,
                ME.no(),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::PrecombatMain),
                // The Wrecker is the only creature, so Control Magic's target is chosen for it.
                THEM.casts(Card::ControlMagic),
                Resolve,
                THEM.controls(WRECKER, 1),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(WRECKER),
                advance_to(2, TurnStep::EndOfCombat),
                ME.life(18),
            ]),
    ];
}
