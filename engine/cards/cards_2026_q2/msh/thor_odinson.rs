// Generated from the card store by `just card header`: notes go below the end marker.
//! Thor Odinson {3}{R}{W}
//! Legendary Creature — God Warrior Hero, 4/4
//!
//! Flying, vigilance, prowess, prowess (Whenever you cast a noncreature spell, this creature gets
//! +1/+1 until end of turn twice.)
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThorOdinson
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::prowess(), Ability::prowess()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const THOR: &str = Card::ThorOdinson;

    pub const SCENARIOS: &[Scenario] = &[
        // Each instance of prowess triggers by itself, and both bonuses end with the turn.
        Scenario::new("Thor Odinson's two prowess abilities each give +1/+1 until end of turn")
            .battlefield(P0, &[THOR, Card::Island, Card::Island, Card::Island])
            .library(P0, &[Card::Island; 10])
            .library(P1, &[Card::Island; 10])
            .hand(P0, &[Prop::UntargetedSpell])
            .actions(&[
                ME.casts(Prop::UntargetedSpell),
                // The controller orders the two triggers.
                Action::order_trigger(P0, THOR, 0),
                Resolve,
                Resolve,
                ME.pt(THOR, 6, 6),
                Resolve,
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::Upkeep),
                ME.pt(THOR, 4, 4),
            ]),
    ];
}
