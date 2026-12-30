// Generated from the card store by `just card header`: notes go below the end marker.
//! Plea for Power {3}{U}
//! Sorcery
//!
//! Will of the council — Starting with you, each player votes for time or knowledge. If time gets
//! more votes, take an extra turn after this one. If knowledge gets more votes or the vote is tied,
//! draw three cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TIME: Amount = Amount::Votes(0);
const KNOWLEDGE: Amount = Amount::Votes(1);

pub static CARD: CardDef = Printed::PleaForPower
    .abilities(&[Ability::spell().effect(&Effect::vote(
        &["time", "knowledge"],
        &if_else(
            Condition::Compare(TIME, Comparison::MoreThan, KNOWLEDGE),
            &extra_turn(you()),
            &draw(you(), 3),
        ),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PLEA: &str = Card::PleaForPower;
    const ISLAND: &str = Card::Island;
    const TIME: u8 = 0;
    const KNOWLEDGE: u8 = 1;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Plea for Power draws three cards on a tied vote")
            .battlefield(P0, &[ISLAND; 4])
            .hand(P0, &[PLEA])
            .library(P0, &[ISLAND; 4])
            .actions(&[
                ME.casts(PLEA),
                Resolve,
                ME.chooses_number(TIME),
                THEM.chooses_number(KNOWLEDGE),
                ME.has(Zone::Hand, ISLAND, 3),
            ]),
        Scenario::new("Plea for Power takes an extra turn when two of three players vote time")
            .seats(3)
            .battlefield(P0, &[ISLAND; 4])
            .hand(P0, &[PLEA])
            .library(P0, &[ISLAND; 3])
            .actions(&[
                ME.casts(PLEA),
                Resolve,
                ME.chooses_number(TIME),
                THEM.chooses_number(KNOWLEDGE),
                Player(P2).chooses_number(TIME),
                advance_to(2, TurnStep::PrecombatMain),
                // Turn 2 is the caster's extra turn, so they have drawn again.
                ME.has(Zone::Hand, ISLAND, 1),
                ME.plays(ISLAND),
            ]),
    ];
}
